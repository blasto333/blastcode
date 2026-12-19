"""Opt in explicitly. One paired run against the pinned loopback server, no retries."""
import argparse
import http.client
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from study import ARMS, digest, encoded, request, studies, verify


def collect(destination):
    pairs = verify()["pairs"]
    with destination.open("x") as out:
        for pair, (skill, key, row) in zip(pairs, studies(), strict=True):
            for arm in sorted(ARMS, key=lambda a: a != pair["first"]):
                body = encoded(request(skill, row, arm))
                conn = http.client.HTTPConnection("127.0.0.1", 18437, timeout=240)
                try:
                    conn.request("POST", "/v1/chat/completions", body.encode(),
                                 {"Content-Type": "application/json"})
                    response = conn.getresponse()
                    if response.status != 200:
                        raise RuntimeError(f"Local HTTP {response.status}")
                    result = json.loads(response.read(1024 * 1024))
                finally:
                    conn.close()
                answer, = result["choices"]
                record = dict(skill=skill, id=key, arm=arm, request_sha256=digest(body),
                              finish=answer["finish_reason"], text=answer["message"]["content"],
                              prompt=result["usage"]["prompt_tokens"],
                              completion=result["usage"]["completion_tokens"])
                print(encoded(record), file=out, flush=True)
                print(skill, key, arm, record["finish"], flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--local-run", type=Path, required=True, help="new JSONL file")
    collect(parser.parse_args().local_run)
