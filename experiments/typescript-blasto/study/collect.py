"""Freeze matched trials or collect one local model's first replies. Never run code."""
import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import hashlib
import http.client
from itertools import groupby
import json
import os
from pathlib import Path
import time

from tasks import tasks

HERE = Path(__file__).resolve().parent
# Both Qwens and smol036 from blasto333/blasto@7c31087, benchmarks/open-model/plain/models.json.
MODELS = json.loads((HERE / "models.json").read_bytes())
ARMS = ("current", "syntax", "familiar")
LIMITS = {"read": 64, "write": 384, "repair": 64}
SETTINGS = dict(temperature=0, seed=42, cache_prompt=True)
WORKERS = 8
CONTEXT = 2048

CURRENT = """fn twice(n: u32) -> u32 {
    n * 2
}

fn main(label: str, limit: u32) {
    let values = [2, 5];
    let mut total: u32 = 0;
    for value in values {
        if value <= limit { total = total + value; }
    }
    print(text.trim(label), " ", twice(total));
}

Use == for equality, if ok { "A" } else { "B" } for a choice and for i in 0..n for a loop from 0 up to but excluding n."""

TYPED = """function twice(n: u32): u32 {
    return n * 2;
}

function main(label: string, limit: u32): void {
    const values = [2, 5];
    let total: u32 = 0;
    for (const value of values) {
        if (value <= limit) { total = total + value; }
    }
    print(text.trim(label), " ", twice(total));
}

Use === for equality, ok ? "A" : "B" for a choice and for (let i = 0; i < n; i++) for a loop from 0 up to but excluding n."""

LIBRARY = """Text calls include text.trim(s), text.upper(s), text.lower(s), text.contains(s, t), text.starts_with(s, t), text.ends_with(s, t), text.replace(s, a, b)."""
METHODS = """Text calls include s.trim(), s.toUpperCase(), s.toLowerCase(), s.includes(t), s.startsWith(t), s.endsWith(t), s.replaceAll(a, b)."""


def guide(arm):
    example = CURRENT if arm == "current" else TYPED
    if arm == "familiar":
        example = example.replace("print(text.trim(label)", "console.log(label.trim()")
    return ("Blasto takes typed inputs in main and checks integer arithmetic. "
            "Division truncates toward zero. Case conversion affects ASCII only. "
            "Each output call joins its arguments with no added spaces and writes one newline. "
            "Only main prints. Example program\n\n" + example + "\n"
            + (METHODS if arm == "familiar" else LIBRARY))


def prompt(arm, task):
    if task["skill"] == "read":
        args, _ = task["cases"][0]
        inputs = [f"{name} = {json.dumps(arg, ensure_ascii=False) if ty == 'str' else arg}"
                  for (name, ty), arg in zip(task["params"], args, strict=True)]
        return "\n".join(["Predict only the exact printed lines. No Markdown or explanation.",
                          task["source"][arm].rstrip(), *inputs, "Output"])
    types = {} if arm == "current" else {"str": "string", "bool": "boolean"}
    params = ", ".join(f"{name} ({types.get(ty, ty)})" for name, ty in task["params"])
    goal = f"Give main these inputs in order, {params}. " + task["request"]
    if task["skill"] == "repair":
        return (goal + f"\nReplace only line {task['line']} of this program (first line is 1). "
                "Return only the replacement line, without a line number, Markdown or explanation.\n"
                + task["broken"][arm])
    return ("Write one complete Blasto program. Return only source code, without tests, "
            "Markdown or explanation. " + goal)


def request(model, arm, task):
    return dict(model=model, max_tokens=LIMITS[task["skill"]], **SETTINGS, messages=[
        {"role": "system", "content": guide(arm)},
        {"role": "user", "content": prompt(arm, task)}])


def digest(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def trials(model, suite):
    # Keep like prompts together. Each arm goes first for two of the six models.
    k = list(MODELS).index(model) % len(ARMS)
    for skill in LIMITS:
        for arm in ARMS[k:] + ARMS[:k]:
            for task in suite:
                if task["skill"] == skill:
                    yield task, arm, request(model, arm, task)


def design():
    suite = list(tasks())
    counts = Counter(t["skill"] for t in suite)
    if set(counts) != set(LIMITS) or min(counts.values()) < 32:
        raise ValueError("Need at least 32 tasks per skill")
    if len({t["id"] for t in suite}) != len(suite):
        raise ValueError("Duplicate task id")
    # One digest per model covers every ordered request, including its settings.
    hashes = {}
    for model in MODELS:
        bodies = [body for _, _, body in trials(model, suite)]
        hashes[model] = digest(bodies)
    return dict(settings=SETTINGS, limits=LIMITS, workers=WORKERS, context_per_slot=CONTEXT,
                tasks=counts, tasks_sha256=digest(suite),
                models_sha256=digest(MODELS), requests_per_model=len(suite) * len(ARMS),
                requests_sha256=hashes)


def verify(path):
    manifest = json.loads(path.read_bytes())
    if manifest != design():
        raise ValueError("Frozen tasks, models or requests changed")
    return digest(manifest)


def verify_weights(model, path):
    pin = MODELS[model]
    with path.open("rb") as weights:
        if (path.stat().st_size != pin["bytes"]
                or hashlib.file_digest(weights, "sha256").hexdigest() != pin["sha256"]):
            raise ValueError("Weights do not match the selected model")


def ask(body, port):
    start = time.monotonic()
    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=900)
    try:
        conn.request("POST", "/v1/chat/completions", json.dumps(body).encode(),
                     {"Content-Type": "application/json"})
        response = conn.getresponse()
        if response.status != 200:
            raise RuntimeError(f"Local server returned HTTP {response.status}")
        data = json.loads(response.read(1024 * 1024))
    finally:
        conn.close()
    seconds = time.monotonic() - start
    if data["model"] != body["model"] or len(data["choices"]) != 1:
        raise ValueError("Expected one reply from the selected model alias")
    choice, usage = data["choices"][0], data["usage"]
    if (usage["prompt_tokens"] + body["max_tokens"] > CONTEXT
            or usage["completion_tokens"] > body["max_tokens"]):
        raise ValueError("Token budget exceeded")
    return dict(reply=choice["message"]["content"], finish_reason=choice["finish_reason"],
                prompt_tokens=usage["prompt_tokens"], completion_tokens=usage["completion_tokens"],
                seconds=round(seconds, 6))


def collect(model, port, stamp, out, ordered=None):
    # A batch includes all tasks in one skill and arm. Request times overlap.
    if ordered is None:
        ordered = trials(model, list(tasks()))
    batches = groupby(ordered, key=lambda t: (t[0]["skill"], t[1]))
    with ThreadPoolExecutor(max_workers=WORKERS) as workers:
        for (skill, arm), batch in batches:
            group = list(batch)
            start = time.monotonic()
            replies = list(workers.map(lambda trial: ask(trial[2], port), group))
            elapsed = round(time.monotonic() - start, 6)
            for (task, _, body), reply in zip(group, replies, strict=True):
                row = dict(model=model, arm=arm, skill=skill, id=task["id"],
                           manifest_sha256=stamp, prompt_sha256=digest(body),
                           batch_seconds=elapsed, **reply)
                print(json.dumps(row, ensure_ascii=False), file=out, flush=True)
            print(model, arm, skill, elapsed, flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="mode", required=True)
    modes.add_parser("freeze").add_argument("manifest", type=Path)
    modes.add_parser("verify").add_argument("manifest", type=Path)
    sub = modes.add_parser("collect")
    sub.add_argument("manifest", type=Path)
    sub.add_argument("--model", required=True, choices=MODELS)
    sub.add_argument("--weights", required=True, type=Path)
    sub.add_argument("--port", type=int, default=18437)
    sub.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    if args.mode == "freeze":
        manifest = design()
        with args.manifest.open("x", encoding="utf-8") as out:
            print(json.dumps(manifest, indent=2), file=out)
        return
    stamp = verify(args.manifest)
    if args.mode == "verify":
        print("Verified frozen study", stamp)
        return
    if "CI" in os.environ or "GITHUB_ACTIONS" in os.environ:
        parser.error("Model collection is disabled in CI")
    verify_weights(args.model, args.weights)
    with args.out.open("x", encoding="utf-8") as out:
        collect(args.model, args.port, stamp, out)


if __name__ == "__main__":
    main()
