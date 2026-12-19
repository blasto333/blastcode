"""Freeze or audit without a model. Collection is local-only, one new chat per request."""
import argparse
import hashlib
import http.client
import json
import os
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from generate import bound_prompt, reading_prompt, writing_prompt

PROTOCOL = HERE / "protocol.json"
MODELS = json.loads((HERE / "models.json").read_bytes())
ADAPTER = "8a2b5b0da084ee00e8e2c3d08f5c36e40c04c4186b265e7a3f4d16ee564b07b5"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def tasks(skill):
    rows = json.loads((HERE / (skill + ".json")).read_bytes())
    if len(rows) != 8 or len({r["id"] for r in rows}) != 8:
        raise ValueError("Expected eight unique tasks")
    return rows


def request(model, skill, arm, row):
    reading = skill == "read"
    if arm == "public":
        guide = HERE / "llms.txt"
    else:
        name = ("reading" if arm == "examples" else "focus") if reading else "cards"
        guide = HERE.parent / "contexts" / (name + ".txt")
    if reading:
        make = reading_prompt if arm == "public" else bound_prompt
        user = make(row["source"], row["args"])
    else:
        user = writing_prompt(row, header=arm == "header")
    messages = [{"role": "system", "content": guide.read_bytes().decode()},
                {"role": "user", "content": user}]
    return json.dumps(dict(model=model, temperature=0, seed=42,
                           max_tokens=64 if reading else 384, messages=messages)).encode()


def cells(model, adapter=False):
    if model not in MODELS or (adapter and model != "qwen15"):
        raise ValueError("Unknown model or adapter combination")
    arms = ["adapter"] if adapter else ["public", "compact", "extra"]
    # Batch by prompt prefix to minimize CPU cost. No chat history or state in requests.
    for label in arms:
        for skill in ("read", "write"):
            arm = ("examples" if skill == "read" else "header") if label == "extra" else label
            for task in tasks(skill):
                yield arm, skill, task["id"], request(model, skill, arm, task)


def design():
    hashes = {}
    for model in MODELS:
        for adapted in ([False, True] if model == "qwen15" else [False]):
            for arm, skill, key, body in cells(model, adapted):
                hashes["/".join([model, arm, skill, key])] = digest(body)
    if len(MODELS) != 6 or len(hashes) != 304:
        raise ValueError("Expected 304 independent requests")
    return {
        "files": {file: digest((HERE / file).read_bytes()) for file in
                  ("read.json", "write.json", "models.json", "llms.txt", "../focus-train.json")},
        "qwen15_focus_gguf": ADAPTER,
        "runtime": "llama.cpp b8076 Q4_K_M, 4096 context, four CPU threads, one slot, one reply.",
        "read": "Exact output, allowing one optional final newline. No fences or trimming.",
        "write": "Allow a single outer Markdown code fence. Require both native and WASI builds, "
                 "requested parameter names and types in order, five exact outputs on both targets "
                 "and any included tests passing. No required implementation.",
        "correction": "One compiler suggestion pass on rejected code. No model retries. "
                      "Score first and corrected copies separately. Unfinished answers fail.",
        "comparisons": "Within model and skill, compact vs public, examples or header vs compact, "
                       "and Qwen 1.5B reading adapter vs identical compact requests on BOTH skills. "
                       "Report wins and losses. No change of defaults on a single small panel.",
        "requests": hashes,
    }


def verify():
    if design() != json.loads(PROTOCOL.read_bytes()):
        raise ValueError("Changed tasks, model, guide, prompts or scoring protocol")


def ask(model, body):
    conn = http.client.HTTPConnection("127.0.0.1", 18437, timeout=300)
    try:
        conn.request("POST", "/v1/chat/completions", body, {"Content-Type": "application/json"})
        response = conn.getresponse()
        if response.status != 200:
            raise RuntimeError(f"Local model returned HTTP {response.status}")
        data = json.loads(response.read(1024 * 1024))
    finally:
        conn.close()
    if data["model"] != model or len(data["choices"]) != 1:
        raise ValueError("Expected one response under the requested alias")
    choice, usage = data["choices"][0], data["usage"]
    if usage["prompt_tokens"] + json.loads(body)["max_tokens"] > 4096:
        raise ValueError("Short context could truncate the request or response")
    return dict(text=choice["message"]["content"], finish=choice["finish_reason"],
                prompt_tokens=usage["prompt_tokens"], completion_tokens=usage["completion_tokens"])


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
        with PROTOCOL.open("x", encoding="utf-8", newline="\n") as out:
            print(json.dumps(design(), indent=2), file=out)
        return
    verify()
    if args.verify:
        print("Verified 304 requests offline")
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
