"""Freeze comparable questions before local inference. Never execute an answer here."""
import argparse
import hashlib
import http.client
import json
import os
from pathlib import Path
import re
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from generate import bound_prompt, reading_prompt, writing_prompt

PINS = HERE / "protocol.json"
MODELS = json.loads((HERE / "models.json").read_bytes())
ADAPTER = "8a2b5b0da084ee00e8e2c3d08f5c36e40c04c4186b265e7a3f4d16ee564b07b5"
LIMITS = {"read": 64, "write": 384}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def tasks(skill):
    files = ("read",) if skill == "read" else ("write-a", "write-b")
    return [row for file in files for row in json.loads((HERE / (file + ".json")).read_bytes())]


def request(model, skill, arm, task, typed):
    if arm == "public":
        guide = HERE / "llms.txt"
    elif skill == "read":
        guide = HERE.parent / "contexts" / "focus.txt"
    elif arm == "cards":
        guide = HERE.parent / "contexts" / "cards.txt"
    else:
        guide = HERE / ("typed.txt" if arm == "typed" else "plain.txt")

    if skill == "read":
        source = task["source"]
        prompt = reading_prompt if arm == "public" else bound_prompt
        user = prompt(source, task["args"])
        if arm == "typed":
            # Keep the same named values, including quoted string arguments.
            user = typed[task["id"]].rstrip() + user.removeprefix(source.rstrip())
    else:
        # State the names and types once. Never show a partial function or solution.
        fields = list(zip(task["names"], task["params"], strict=True))
        types = {"str": "string", "bool": "boolean"} if arm == "typed" else {}
        names = ", ".join(f"{n} ({types.get(t, t)})" for n, t in fields)
        body = re.sub(r"^Use (?:fn )?main\([^)]+\)\. ", "", task["task"])
        if body == task["task"]:
            raise ValueError("Expected a signature followed by the request")
        user = writing_prompt({"task": f"Give main these inputs in order, {names}. {body}"})
    messages = [{"role": "system", "content": guide.read_bytes().decode()},
                {"role": "user", "content": user}]
    return json.dumps(dict(model=model, temperature=0, seed=42,
                           max_tokens=LIMITS[skill], messages=messages)).encode()


def cells(model, adapter=False):
    if model not in MODELS or (adapter and model != "qwen15"):
        raise ValueError("Invalid model selection")
    typed = json.loads((HERE / "typed.json").read_bytes())
    for skill in LIMITS:
        arms = ["public", "plain", "typed"]
        if skill == "write":
            arms.insert(1, "cards")
        # Keep prefixes together. Alternate which syntax goes first across models.
        if list(MODELS).index(model) % 2:
            arms.reverse()
        for arm in (["adapter"] if adapter else arms):
            for task in tasks(skill):
                if arm == "typed" and task["category"] == "loop":
                    continue
                yield arm, skill, task["id"], request(model, skill, arm, task, typed)


def design():
    files = ("models.json", "read.json", "write-a.json", "write-b.json", "typed.json",
             "llms.txt", "plain.txt", "typed.txt", "../contexts/cards.txt", "../contexts/focus.txt",
             "../focus-train.json", "controls.jsonl", "lower.cjs")
    pins = {}
    for model in MODELS:
        for adapter in ([False, True] if model == "qwen15" else [False]):
            for arm, skill, key, body in cells(model, adapter):
                pins["/".join((model, arm, skill, key))] = digest(body)
    if len(MODELS) != 6 or len(pins) != 1312:
        raise ValueError("Expected 208 requests per model plus 64 adapter requests")
    return dict(files={f: digest((HERE / f).read_bytes()) for f in files},
                adapter=ADAPTER, requests=pins)


def verify():
    if design() != json.loads(PINS.read_bytes()):
        raise ValueError("Changed protocol or fixtures")


def ask(model, body):
    start = time.monotonic_ns()
    conn = http.client.HTTPConnection("127.0.0.1", 18437, timeout=300)
    try:
        conn.request("POST", "/v1/chat/completions", body, {"Content-Type": "application/json"})
        response = conn.getresponse()
        if response.status != 200:
            raise RuntimeError(f"Local model returned HTTP {response.status}")
        data = json.loads(response.read(1024 * 1024))
    finally:
        conn.close()
    ms = round((time.monotonic_ns() - start) / 1e6, 2)
    if data["model"] != model or len(data["choices"]) != 1:
        raise ValueError("Expected one response from the selected alias")
    choice, usage = data["choices"][0], data["usage"]
    if usage["prompt_tokens"] + json.loads(body)["max_tokens"] > 4096:
        raise ValueError("Request could exceed the context limit")
    return dict(text=choice["message"]["content"], finish=choice["finish_reason"],
                prompt_tokens=usage["prompt_tokens"], completion_tokens=usage["completion_tokens"],
                elapsed_ms=ms)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--freeze", action="store_true")
    mode.add_argument("--verify", action="store_true")
    mode.add_argument("--model", choices=MODELS)
    parser.add_argument("--adapter", action="store_true")
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    if bool(args.model) != bool(args.out) or (args.adapter and args.model != "qwen15"):
        parser.error("Use --model and --out together. Only qwen15 supports --adapter.")
    if args.freeze:
        pins = design()
        with PINS.open("x", encoding="utf-8", newline="\n") as out:
            print(json.dumps(pins, indent=2), file=out)
        return
    verify()
    if args.verify:
        print("Verified 1312 requests offline")
        return
    if "CI" in os.environ or "GITHUB_ACTIONS" in os.environ:
        parser.error("Collect replies outside CI")
    with args.out.open("x", encoding="utf-8", newline="\n") as out:
        for arm, skill, key, body in cells(args.model, args.adapter):
            reply = ask(args.model, body)
            row = dict(model=args.model, arm=arm, skill=skill, id=key, request=digest(body), **reply)
            print(json.dumps(row, ensure_ascii=False), file=out, flush=True)
            print(args.model, arm, key, row["finish"], row["completion_tokens"], flush=True)


if __name__ == "__main__":
    main()
