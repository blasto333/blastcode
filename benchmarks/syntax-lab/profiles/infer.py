"""Freeze or verify the paired profiles offline. Only --model contacts localhost."""
import argparse
import hashlib
import http.client
import json
import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROTOCOL = HERE / "protocol.json"
PROFILES = ("blasto", "python", "rust")
LIMITS = {"read": 32, "write": 192, "repair": 192}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def example(profile):
    if profile == "python":
        return """def count_even(limit: int) -> int:
    hits: int = 0
    for n in range(limit):
        if n % 2 == 0:
            hits = hits + 1
    return hits"""
    pure = " !pure" if profile == "blasto" else ""
    return f"fn count_even(limit: u32) -> u32{pure} " + """{
    let mut hits: u32 = 0;
    for n in 0..limit {
        if n % 2 == 0 { hits = hits + 1; }
    }
    hits
}"""


def prompt(task, profile, skill):
    language = profile.title()
    if skill == "read":
        args = ", ".join(map(str, task["cases"][3][0]))
        return (f"Read this {language} function.\n\n{task['source'][profile]}\n\n"
                f"What does {task['id']}({args}) return? "
                "Reply with only the exact decimal integer. No whitespace or explanation.")
    intro = (f"Here is an example of a typed {language} function.\n\n{example(profile)}\n\n"
             f"{task['task']}\n")
    if skill == "write":
        return (intro + f"Write one complete {language} function. Return only the function, "
                "without Markdown or explanation. Use this exact first line.\n"
                + task["header"][profile])
    return (intro + f"Repair this {language} function. Change only the one incorrect operator. "
            "Keep every other character, including spaces and line breaks, unchanged. "
            "Return only the whole corrected function without Markdown or explanation.\n\n"
            + task["broken"][profile])


def cells(model):
    models = list(json.loads((HERE / "models.json").read_bytes()))
    tasks = json.loads((HERE / "tasks.json").read_bytes())
    if len(models) != 6 or len(tasks) != 8 or len({t["id"] for t in tasks}) != 8:
        raise ValueError("Expected six model aliases and eight distinct tasks")
    for index, task in enumerate(tasks):
        first = (models.index(model) + index) % len(PROFILES)
        for skill, limit in LIMITS.items():
            for profile in PROFILES[first:] + PROFILES[:first]:
                message = {"role": "user", "content": prompt(task, profile, skill)}
                body = dict(model=model, temperature=0, seed=42, max_tokens=limit, messages=[message])
                yield profile, task["id"], skill, json.dumps(body).encode("ascii")


def manifest():
    models = (HERE / "models.json").read_bytes()
    requests = {
        model: [dict(profile=p, id=i, skill=s, sha256=digest(body))
                for p, i, s, body in cells(model)]
        for model in json.loads(models)
    }
    if sum(map(len, requests.values())) != 432:
        raise ValueError("Expected 432 requests")
    return {
        "models_sha256": digest(models),
        "tasks_sha256": digest((HERE / "tasks.json").read_bytes()),
        "design": "Eight matched tasks in Blasto, Python and Rust. Rotate the first language "
                  "by task and model. Write and repair each show one matched example.",
        "sampling": "One independent chat per cell, temperature 0, seed 42. Allow 32 tokens "
                    "for reading and 192 for writing and repair. No retries, feedback or tests "
                    "in prompts. Count unfinished answers as failures.",
        "read": "Use the fourth case. Require the exact decimal integer, with no other characters.",
        "code": "Allow one outer Markdown code fence and one final newline. Preserve other text.",
        "write": "Require the exact header, one complete function, all five cases correct and "
                 "the requested loops or typed locals.",
        "repair": "Primary score requires exact restoration of the original function. Report "
                  "behavior on all five cases separately.",
        "report": "Report each model, profile and skill separately. These results describe "
                  "the sampled helpers and models only. Make no universal language claims.",
        "requests": requests,
    }


def verify():
    pins = json.loads(PROTOCOL.read_bytes())
    if manifest() != pins:
        raise ValueError("Protocol, fixtures, models or requests changed")
    return pins


def ask(model, body):
    conn = http.client.HTTPConnection("127.0.0.1", 18437, timeout=240)
    try:
        conn.request("POST", "/v1/chat/completions", body, {"Content-Type": "application/json"})
        response = conn.getresponse()
        if response.status != 200:
            raise RuntimeError(f"Local server returned HTTP {response.status}")
        data = json.loads(response.read(1024 * 1024))
    finally:
        conn.close()
    if data["model"] != model or len(data["choices"]) != 1:
        raise ValueError("Expected one answer from the requested model alias")
    choice, usage = data["choices"][0], data["usage"]
    return dict(text=choice["message"]["content"], finish=choice["finish_reason"],
                prompt_tokens=usage["prompt_tokens"], completion_tokens=usage["completion_tokens"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--freeze", action="store_true")
    action.add_argument("--verify", action="store_true")
    action.add_argument("--model", metavar="ALIAS")
    parser.add_argument("--out", type=Path, metavar="NEW_JSONL")
    args = parser.parse_args()
    if (args.model is None) != (args.out is None):
        parser.error("Use --model and --out together")
    if args.freeze:
        protocol = manifest()
        with PROTOCOL.open("x", encoding="utf-8", newline="\n") as out:
            print(json.dumps(protocol, indent=2), file=out)
        return
    pins = verify()
    if args.verify:
        print("Verified 432 requests offline")
        return
    if args.model not in pins["requests"]:
        parser.error("Unknown model alias")
    if "CI" in os.environ or "GITHUB_ACTIONS" in os.environ:
        parser.error("Inference is disabled in CI")
    with args.out.open("x", encoding="utf-8", newline="\n") as out:
        for cell, pin in zip(cells(args.model), pins["requests"][args.model], strict=True):
            profile, task, skill, body = cell
            if dict(profile=profile, id=task, skill=skill, sha256=digest(body)) != pin:
                raise ValueError("Request changed after verification")
            row = dict(model=args.model, **pin, **ask(args.model, body))
            print(json.dumps(row, ensure_ascii=False), file=out, flush=True)
            print(args.model, profile, task, skill, row["finish"], flush=True)


if __name__ == "__main__":
    main()
