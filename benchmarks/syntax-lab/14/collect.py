"""Assemble the frozen prompts. Only --collect contacts a loopback server."""
import argparse
import hashlib
import http.client
import json
from pathlib import Path

from dialect import render

HERE = Path(__file__).resolve().parent
PLAN = json.loads((HERE / "protocol.json").read_bytes())
DATA = HERE.parents[2] / PLAN["selection"]["root"]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def fixtures():
    # generate.py records prompt provenance only. It is never loaded.
    for name, expected in PLAN["selection"]["sha256"].items():
        if name == "generate.py":
            continue
        if sha((DATA / name).read_bytes()) != expected:
            raise ValueError(f"Wrong snapshot for {name}")
    rows = {}
    for name, case in PLAN["cases"].items():
        data = json.loads((DATA / case["file"]).read_bytes())
        row, = [r for r in data if r["id"] == name]
        if "source" in row and sha(row["source"].encode()) != case["source_sha256"]:
            raise ValueError(f"Wrong source for {name}")
        saved = row["cases"] if "task" in row else [(row["args"], row["expected"])]
        if {arg: want for [arg], want in saved} != case["saved"]:
            raise ValueError(f"Wrong cases for {name}")
        rows[name] = row
    return rows


def request(row, skill, arm):
    case = PLAN["cases"][row["id"]]
    prompts = PLAN["prompts"]
    example = prompts["example"].replace("items[i]", PLAN["arms"][arm])
    system = prompts[skill]["system"] + "\n\n" + example
    user = prompts[skill]["user"]
    if skill == "writing":
        user += row["task"]
    elif skill == "reading":
        user += "\n\n" + render(row["source"], arm).rstrip() + "\n" + case["binding"] + "\nOutput:"
    elif skill == "repair":
        if row["source"].count(case["rhs"]) != 1:
            raise ValueError("Ambiguous repair site")
        user += "\n\n" + row["source"].replace(case["rhs"], "???").rstrip()
    else:
        raise ValueError(skill)
    return {
        **PLAN["inference"], "max_tokens": PLAN["inference"]["max_tokens"][skill],
        "messages": [{"role": "system", "content": system}, {"role": "user", "content": user}],
    }


def requests():
    rows = fixtures()
    arms = list(PLAN["arms"])
    for skill, names in PLAN["skills"].items():
        for name in names:
            for arm in arms:
                payload = json.dumps(request(rows[name], skill, arm)).encode()
                yield {"skill": skill, "id": name, "arm": arm, "request_sha256": sha(payload)}, payload
            arms.reverse()


def query(payload):
    conn = http.client.HTTPConnection("127.0.0.1", 18437, timeout=240)
    try:
        conn.request("POST", "/v1/chat/completions", payload, {"Content-Type": "application/json"})
        response = conn.getresponse()
        if response.status != 200:
            raise RuntimeError(f"Local server HTTP {response.status}")
        result = json.loads(response.read(1024 * 1024))
    finally:
        conn.close()
    answer, = result["choices"]
    return {"finish": answer["finish_reason"], "text": answer["message"]["content"],
            "prompt_tokens": result["usage"]["prompt_tokens"],
            "completion_tokens": result["usage"]["completion_tokens"]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--collect", type=Path, help="New JSONL file, one shot per condition")
    args = parser.parse_args()
    if not args.collect:
        for meta, payload in requests():
            print(meta, json.loads(payload)["messages"])
        return
    with args.collect.open("x", encoding="utf-8") as out:
        for meta, payload in requests():
            answer = query(payload)
            print(json.dumps({**meta, **answer}, ensure_ascii=False), file=out, flush=True)
            print(meta["skill"], meta["id"], meta["arm"], answer["finish"], flush=True)


if __name__ == "__main__":
    main()
