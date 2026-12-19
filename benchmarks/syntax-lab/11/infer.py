"""One fresh local request per frozen condition. Never compile model replies here."""
import argparse
import http.client
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from study import ARMS, pairs, request, sha, verify


def jobs():
    verify()
    for i, (skill, name, _, task) in enumerate(pairs()):
        for arm in ARMS[::1 if i % 2 == 0 else -1]:
            yield (skill, name, arm), request(skill, arm, task)


def completions(path, *, generate=False):
    with path.open("x" if generate else "r", encoding="utf-8") as stream:
        for (skill, name, arm), body in jobs():
            if generate:
                conn = http.client.HTTPConnection("127.0.0.1", 18437, timeout=240)
                try:
                    conn.request("POST", "/v1/chat/completions", json.dumps(body).encode(),
                                 {"Content-Type": "application/json"})
                    response = conn.getresponse()
                    if response.status != 200:
                        raise RuntimeError(response.status)
                    result = json.loads(response.read(1024 * 1024))
                finally:
                    conn.close()
                answer, = result["choices"]
                record = dict(skill=skill, id=name, arm=arm, request=sha(body),
                              finish=answer["finish_reason"], text=answer["message"]["content"],
                              prompt=result["usage"]["prompt_tokens"],
                              completion=result["usage"]["completion_tokens"])
                print(json.dumps(record, ensure_ascii=False), file=stream, flush=True)
            else:
                record = json.loads(next(stream))
                if (record["skill"], record["id"], record["arm"], record["request"]) != (
                        skill, name, arm, sha(body)):
                    raise ValueError("Missing or unmatched answer")
            yield record
        if not generate and stream.read():
            raise ValueError("Extra answers")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--new-local-run", action="store_true", help="Opt in to local inference")
    parser.add_argument("path", type=Path)
    args = parser.parse_args()
    for record in completions(args.path, generate=args.new_local_run):
        print(record["skill"], record["id"], record["arm"], record["finish"], record["completion"],
              flush=True)
