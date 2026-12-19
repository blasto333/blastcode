"""Collect the frozen requests once from an already running loopback llama-server."""
import argparse
import http.client
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from study import MODEL, digest, requests, verify


def complete(payload):
    conn = http.client.HTTPConnection("127.0.0.1", 18437, timeout=240)
    try:
        conn.request("POST", "/v1/chat/completions", json.dumps(payload).encode(),
                     {"Content-Type": "application/json"})
        response = conn.getresponse()
        if response.status != 200:
            raise RuntimeError(f"local server HTTP {response.status}")
        result = json.loads(response.read(1024 * 1024))
    finally:
        conn.close()
    if result["model"] != MODEL or len(result["choices"]) != 1:
        raise ValueError("wrong model or answer count")
    choice = result["choices"][0]
    usage = result["usage"]
    return dict(text=choice["message"]["content"], finish=choice["finish_reason"],
                prompt_tokens=usage["prompt_tokens"], completion_tokens=usage["completion_tokens"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stage", choices=["primary", "repeat"])
    parser.add_argument("out", type=Path, help="New JSONL file. Inspect before any scoring.")
    args = parser.parse_args()
    verify()
    with args.out.open("x", encoding="utf-8") as out:
        for key, payload in requests(args.stage):
            row = dict(key=key, request_sha256=digest(payload), **complete(payload))
            print(json.dumps(row, ensure_ascii=False), file=out, flush=True)
            print(*key, row["finish"], row["completion_tokens"], flush=True)


if __name__ == "__main__":
    main()
