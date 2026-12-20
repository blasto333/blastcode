"""Collect paired, independent replies locally. No execution or training here."""
import argparse
import hashlib
import http.client
import json
import os
from pathlib import Path
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "compact")]
from holdout import messages, tasks
from probes import DEMONSTRATIONS, EXTRA, add_example
import server

ARMS = ("blasto", "typescript")
LIMITS = {"read": 64, "write": 256, "repair": 192}
PIN = HERE / "protocol.json"


def digest(data):
    return hashlib.sha256(json.dumps(data, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def trials(model, example=False, control=False):
    # Balance which language comes first by model and task.
    for i, task in enumerate(tasks()):
        if (example or control) and task["id"] not in DEMONSTRATIONS:
            continue
        first = (list(server.MODELS).index(model) + i) % 2
        for arm in ARMS[first:] + ARMS[:first]:
            body = dict(model=model, temperature=0, seed=42, cache_prompt=True,
                        max_tokens=LIMITS[task["skill"]], messages=messages(task, arm))
            if example:
                add_example(body, task)
            yield task, arm, body


def protocol(example=False, control=False):
    data = dict(models=digest(server.MODELS), tasks=digest(list(tasks())), runtime=server.SHA256,
                budgets=LIMITS, requests={model: digest(list(trials(model, example, control))) for model in server.MODELS})
    if example or control:
        data["probes"] = digest(EXTRA)
    return data


def verify(example=False, control=False):
    path = HERE / "probe-protocol.json" if example else PIN
    if control:
        path = HERE / "control-protocol.json"
    frozen = json.loads(path.read_bytes())
    if frozen != protocol(example, control):
        raise ValueError("Models, cases or prompts differ from the frozen protocol")
    return digest(frozen)


def ask(body, port):
    start = time.monotonic()
    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=300)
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
    if (usage["prompt_tokens"] + body["max_tokens"] > 4096
            or usage["completion_tokens"] > body["max_tokens"]):
        raise ValueError("Token budget exceeded")
    return dict(reply=choice["message"]["content"], finish_reason=choice["finish_reason"],
                prompt_tokens=usage["prompt_tokens"], completion_tokens=usage["completion_tokens"],
                seconds=round(seconds, 6))


def collect(model, out, example=False, control=False):
    if "CI" in os.environ or "GITHUB_ACTIONS" in os.environ:
        raise RuntimeError("No model collection in CI")
    stamp = verify(example, control)
    threads = 1 if (example or control) else 4
    with server.running(model, threads=threads) as port, out.open("x", encoding="utf-8") as f:
        for task, arm, body in trials(model, example, control):
            row = dict(model=model, arm=arm, skill=task["skill"], id=task["id"],
                       manifest_sha256=stamp, prompt_sha256=digest(body), **ask(body, port))
            print(json.dumps(row), file=f, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("model", choices=server.MODELS)
    parser.add_argument("out", type=Path)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--example", action="store_true")
    modes.add_argument("--control", action="store_true")
    args = parser.parse_args()
    collect(args.model, args.out, args.example, args.control)
