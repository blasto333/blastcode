"""Try one local correction per failure. Never execute a reply or overwrite it."""
import argparse
import hashlib
import http.client
import json
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
PROMPT = ("Write a complete Blasto program in a single .blasto file. "
          "Return only source code, without Markdown or explanation. ")


def apply_edits(code, edits):
    # Compiler ranges are UTF-8 byte offsets in the unchanged file.
    data = code.encode()
    result = bytearray()
    offset = 0
    for edit in edits:
        start, end = edit["start"], edit["end"]
        if not offset <= start < end <= len(data):
            raise ValueError("Invalid or overlapping suggestion")
        result.extend(data[offset:start])
        result.extend(edit["replace"].encode())
        offset = end
    result.extend(data[offset:])
    return result.decode()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", required=True, type=Path)
    parser.add_argument("--reviewed", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--port", type=int, default=18437)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--suggest", action="store_true", help="Use only compiler edits, without a model")
    mode.add_argument("--restart", action="store_true", help="Retry with the diagnostic and no failed answer")
    suite_flags = parser.add_mutually_exclusive_group()
    suite_flags.add_argument("--fresh-v2", action="store_true", help="Use the independent follow-up writing tasks")
    suite_flags.add_argument("--focus", action="store_true", help="Use focused guides compiler suggestions")
    suite_flags.add_argument("--spacing", action="store_true", help="Use spacing compiler suggestions")
    suite_flags.add_argument("--cards", action="store_true", help="Use short examples compiler suggestions")
    suite_flags.add_argument("--mixed", action="store_true", help="Use mixed writing compiler suggestions")
    suite_flags.add_argument("--labels", action="store_true", help="Use label and decision compiler suggestions")
    suite_flags.add_argument("--paired", action="store_true", help="Use the paired writing study")
    suite_flags.add_argument("--blind", action="store_true", help="Use the 32 writing tasks")
    args = parser.parse_args()
    if (args.labels or args.spacing or args.mixed or args.cards or args.focus or args.fresh_v2) and not args.suggest:
        parser.error("--labels, --spacing, --mixed, --cards, --focus and --fresh-v2 test compiler suggestions only")
    context = (args.reviewed / "llms.txt").read_bytes()
    digest = hashlib.sha256(context).hexdigest()
    args.out.mkdir(parents=True, exist_ok=False)
    (args.out / "llms.txt").write_bytes(context)
    from score import source
    name = "blind-writing.json" if args.blind else "fresh-writing.json"
    if args.labels:
        name = "labels-writing.json"
    if args.spacing:
        name = "spacing-writing.json"
    if args.mixed:
        name = "mixed-writing.json"
    if args.cards:
        name = "cards-writing.json"
    if args.focus:
        name = "focus-writing.json"
    if args.fresh_v2:
        name = "fresh-writing-v2/tasks.json"
    tasks = (HERE / ("paired-writing.json" if args.paired else name)).read_bytes()
    suite = hashlib.sha256(tasks).hexdigest()
    for task in json.loads(tasks):
        name = task["id"] + ".json"
        raw = (args.reviewed / name).read_bytes()
        first = json.loads(raw)
        if (first["id"] != task["id"] or first["context_sha256"] != digest
                or first.get("suite_sha256", suite) != suite):
            raise ValueError("Wrong task or context")
        with tempfile.TemporaryDirectory() as tmp:
            file = Path(tmp) / "main.blasto"
            code = source(first["text"])
            file.write_bytes(code.encode())
            flags = ["--suggest"] if args.suggest else []
            check = subprocess.run([args.blasto.resolve(), "check", file, "--json", *flags],
                                   cwd=tmp, capture_output=True, timeout=30)
            info = json.loads(check.stdout)
        if not check.returncode and info["ok"]:
            (args.out / name).write_bytes(raw)
            continue
        if info.get("code") not in ("parse", "compile"):
            raise RuntimeError(f"Unexpected compiler error in {name}")
        if args.suggest:
            edits = info.get("edits")
            if edits:
                first["text"] = apply_edits(code, edits)
                first["compiler_edits"] = edits
                raw = (json.dumps(first, ensure_ascii=False) + "\n").encode()
                print(task["id"], len(edits), "edits")
            (args.out / name).write_bytes(raw)
            continue
        diagnostic = {k: info[k] for k in ("line", "column", "message", "hint") if k in info}
        messages = [
            {"role": "system", "content": context.decode()},
            {"role": "user", "content": PROMPT + task["task"]},
            {"role": "assistant", "content": first["text"]},
            {"role": "user", "content": "Fix the compiler error. Return only the complete corrected Blasto source. "
             + json.dumps(diagnostic, ensure_ascii=False)},
        ]
        if args.restart:
            messages = messages[:2]
            messages[1]["content"] += ("\nA previous answer failed Blasto's compiler. "
                                      "Try a new solution that avoids this mistake. "
                                      + json.dumps(diagnostic, ensure_ascii=False))
        request = {"model": first["model"], "temperature": 0, "seed": 42, "max_tokens": 384,
                   "messages": messages}
        conn = http.client.HTTPConnection("127.0.0.1", args.port, timeout=240)
        try:
            conn.request("POST", "/v1/chat/completions", json.dumps(request).encode(),
                         {"Content-Type": "application/json"})
            response = conn.getresponse()
            if response.status != 200:
                raise RuntimeError(f"Local model returned HTTP {response.status}")
            result = json.loads(response.read(1024 * 1024))
        finally:
            conn.close()
        answer = result["choices"][0]
        reply = {"id": first["id"], "context_sha256": digest, "model": first["model"],
                 "diagnostic": diagnostic, "usage": result["usage"],
                 "finish": answer["finish_reason"], "text": answer["message"]["content"]}
        (args.out / name).write_text(json.dumps(reply, ensure_ascii=False) + "\n", encoding="utf-8")
        print(task["id"], info["code"], answer["finish_reason"], flush=True)


if __name__ == "__main__":
    main()
