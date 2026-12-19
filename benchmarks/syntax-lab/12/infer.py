"""Opt-in local generation only. Never run model replies here."""
import argparse
import http.client
import json
from pathlib import Path

from plan import ARMS, sha, verify


def requests(plan):
    for i, case in enumerate(plan["cases"]):
        skill = case["skill"]
        for arm in ARMS[::1 if i % 2 == 0 else -1]:
            payload = dict(model=plan["model"], temperature=plan["temperature"],
                           seed=plan["seed"], max_tokens=plan["max_tokens"][skill],
                           cache_prompt=False, messages=[
                               dict(role="system", content=plan["system"][skill][arm]),
                               dict(role="user", content=case["user"][arm])])
            yield (skill, case["id"], arm), json.dumps(payload, ensure_ascii=False)


def generate(path):
    plan = verify()
    with path.open("x", encoding="utf-8") as out:
        for (skill, key, arm), body in requests(plan):
            conn = http.client.HTTPConnection("127.0.0.1", 18437, timeout=180)
            try:
                conn.request("POST", "/v1/chat/completions", body.encode(),
                             {"Content-Type": "application/json"})
                response = conn.getresponse()
                if response.status != 200:
                    raise RuntimeError(response.status)
                result = json.load(response)
            finally:
                conn.close()
            choice, = result["choices"]
            usage = result["usage"]
            record = dict(skill=skill, id=key, arm=arm, request_sha256=sha(body),
                          text=choice["message"]["content"], finish=choice["finish_reason"],
                          prompt=usage["prompt_tokens"], completion=usage["completion_tokens"])
            print(json.dumps(record, ensure_ascii=False), file=out, flush=True)
            print(skill, key, arm, record["completion"], flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--local-qwen", type=Path, required=True, help="new JSONL file")
    generate(parser.parse_args().local_qwen)
