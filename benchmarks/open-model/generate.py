"""Get one independent completion per task from a local, text-only chat server."""
import argparse
import hashlib
import http.client
import json
from pathlib import Path
import time

HERE = Path(__file__).resolve().parent
INSTRUCTION = "Write a complete Blasto program in a single .blasto file. Return only source code, without Markdown or explanation. "


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rust", action="store_true", help="Run the same tasks in Rust 2021 with no Blasto context")
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--probes", action="store_true", help="Use the four extra tasks")
    group.add_argument("--holdout", action="store_true", help="Use the eight fresh tasks")
    parser.add_argument("--context", type=Path, help="Public llms.txt, read verbatim")
    parser.add_argument("--model", required=True)
    parser.add_argument("--port", type=int, default=18437)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    if args.rust == bool(args.context):
        parser.error("choose --rust or --context")
    context = b"" if args.rust else args.context.read_bytes()
    tasks = HERE / ("holdout.json" if args.holdout else "probes.json" if args.probes else "tasks.json")
    digest = hashlib.sha256(context).hexdigest()
    args.out.mkdir(parents=True, exist_ok=False)
    (args.out / "llms.txt").write_bytes(context)
    for task in json.loads(tasks.read_text(encoding="utf-8")):
        prompt = INSTRUCTION + task["task"]
        if args.rust:
            prompt = prompt.replace("Blasto", "Rust").replace(".blasto file", ".rs file using Rust 2021 and the standard library")
        messages = [{"role": "user", "content": prompt}]
        if context:
            messages.insert(0, {"role": "system", "content": context.decode("utf-8")})
        # Never share answers, test vectors, previous turns or compiler output.
        request = {
            "model": args.model, "temperature": 0, "seed": 42, "max_tokens": 384,
            "messages": messages,
        }
        conn = http.client.HTTPConnection("127.0.0.1", args.port, timeout=240)
        start = time.monotonic()
        try:
            conn.request("POST", "/v1/chat/completions", json.dumps(request).encode(),
                         {"Content-Type": "application/json"})
            response = conn.getresponse()
            if response.status != 200:
                raise SystemExit(f"Local model returned HTTP {response.status}")
            result = json.loads(response.read(1024 * 1024))
        finally:
            conn.close()
        answer = result["choices"][0]
        record = {
            "id": task["id"], "context_sha256": digest, "model": args.model,
            "seconds": round(time.monotonic() - start, 3), "usage": result["usage"],
            "finish": answer["finish_reason"], "text": answer["message"]["content"],
        }
        (args.out / (task["id"] + ".json")).write_text(
            json.dumps(record, ensure_ascii=False) + "\n", encoding="utf-8")
        print(task["id"], record["finish"], record["usage"]["completion_tokens"], flush=True)


if __name__ == "__main__":
    main()
