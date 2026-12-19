"""One explicit local generation per frozen request. No execution or retries."""
import argparse
from http.client import HTTPConnection
import json
import os
from pathlib import Path
import time

from freeze import verify, encoded
import study as s


def local(path, payload):
    conn = HTTPConnection("127.0.0.1", 18437, timeout=240)
    try:
        conn.request("POST", path, json.dumps(payload).encode(), {"Content-Type": "application/json"})
        response = conn.getresponse()
        if response.status != 200:
            raise RuntimeError(f"Local server returned {response.status}")
        return json.loads(response.read(1024 * 1024))
    finally:
        conn.close()


def tokens(text):
    return len(local("/tokenize", dict(content=text, add_special=False, parse_special=False))["tokens"])


def collect(out):
    for key, skill, row, lang in s.cells():
        path = out / (key.replace("/", "-") + ".json")
        body = s.request(skill, row, lang)
        stamp = s.digest(encoded(body))
        if path.is_file():
            if json.loads(path.read_bytes())["request"] != stamp:
                raise ValueError(key)
            continue
        # If interrupted in flight, investigate manually. Never silently resample.
        with path.open("x") as file:
            start = time.monotonic()
            result = local("/v1/chat/completions", body)
            choice, = result["choices"]
            record = dict(key=key, request=stamp, text=choice["message"]["content"],
                          finish=choice["finish_reason"], prompt=result["usage"]["prompt_tokens"],
                          completion=result["usage"]["completion_tokens"],
                          seconds=round(time.monotonic() - start, 3))
            print(json.dumps(record, ensure_ascii=False), file=file)
        print(key, record["completion"], record["seconds"], flush=True)


def overhead():
    sizes = {}
    for key, skill, row, lang in s.cells():
        if skill != "repair":
            code = s.reference(skill, row, lang)
            sizes[key] = [tokens(code), tokens(s.wrap(row, lang, code))]
    print(json.dumps(sizes, sort_keys=True, separators=(",", ":")))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    opt = parser.add_mutually_exclusive_group(required=True)
    opt.add_argument("--generate", type=Path, metavar="DIRECTORY")
    opt.add_argument("--tokenize", action="store_true")
    args = parser.parse_args()
    if os.getenv("CI"):
        parser.error("Local use only")
    verify()
    if args.tokenize:
        overhead()
    else:
        args.generate.mkdir(parents=True, exist_ok=True)
        collect(args.generate)
