"""One opt-in local run. Record raw responses, never execute them."""
import argparse
import hashlib
import http.client
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from plan import ARMS, WEIGHTS, digest, frozen, inventory, payload


def requests():
    plan = frozen()
    selected = inventory()[1]
    for skill, key, first in plan["skill_id_first_arm"]:
        for arm in (first, *[a for a in ARMS if a != first]):
            data = payload(selected[key][1], skill, arm)
            if digest(data) != plan["items"][key]["requests"][skill][arm]:
                raise ValueError("request mismatch")
            yield dict(skill=skill, id=key, arm=arm, request=digest(data)), data


def ask(request):
    server = http.client.HTTPConnection("127.0.0.1", 18437, timeout=300)
    try:
        server.request("POST", "/v1/chat/completions", json.dumps(request),
                       {"Content-Type": "application/json"})
        response = server.getresponse()
        if response.status != 200:
            raise RuntimeError(response.status)
        reply = json.load(response)
    finally:
        server.close()
    [choice] = reply["choices"]
    return dict(answer=choice["message"]["content"], finish=choice["finish_reason"],
                prompt=reply["usage"]["prompt_tokens"], completion=reply["usage"]["completion_tokens"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--weights", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    with args.weights.open("rb") as weights:
        if hashlib.file_digest(weights, "sha256").hexdigest() != WEIGHTS:
            raise ValueError("incorrect model")
    jobs = list(requests())
    with args.out.open("x", encoding="utf-8") as out:
        for tag, request in jobs:
            result = ask(request)
            print(json.dumps({**tag, **result}, ensure_ascii=False), file=out, flush=True)
            print(tag["skill"], tag["id"], tag["arm"], result["finish"], flush=True)
