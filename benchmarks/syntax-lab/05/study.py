"""Reconstruct frozen session 05 requests. Only --generate contacts a local model."""

import argparse
import hashlib
import http.client
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
DATA = HERE.parents[1] / "open-model"
sys.path.insert(0, str(HERE))
sys.path.insert(1, str(DATA))
import generate
import variant

ARMS = ("current", "var")
PLAN = json.loads((HERE / "protocol.json").read_bytes())


def sha(value):
    if isinstance(value, str):
        value = value.encode()
    return hashlib.sha256(value).hexdigest()


def pack(value):
    return json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",", ":"))


def key(skill, item):
    return f"{skill}/{item['file']}/{item['id']}"


def tasks():
    """Load by suite and ID. Never rely on ID alone or include training files."""
    for skill, rows in PLAN["cases"].items():
        for item in rows:
            suite = json.loads((DATA / item["file"]).read_bytes())
            task, = [row for row in suite if row["id"] == item["id"]]
            if skill == "write":
                task.setdefault("params", ["u32"])
                if task["id"] in ("loop", "savings"):
                    task["loop"] = True
            else:
                assert variant.to_let_mut(variant.to_var(task["source"])) == task["source"]
            yield skill, item, task


def paired(skill, item, original, arm):
    task = original.copy()
    if skill != "write" and arm == "var":
        task["source"] = variant.to_var(original["source"])
    if skill == "repair":
        task["line"] = item["line"]
        lines = task["source"].splitlines(keepends=True)
        pos = task["line"] - 1
        token = "var " if arm == "var" else "let mut "
        assert lines[pos].lstrip().startswith(token)
        lines[pos] = lines[pos].replace(token, "let ", 1)
        task["broken"] = "".join(lines)
    return task


def request(skill, task, arm):
    setup = PLAN["prompts"][skill]
    context = (DATA / setup["context"]).read_text(encoding="utf-8")
    # Omit the unrelated example test in both arms. No evaluation data here.
    context = context.replace("test cost(2) == 6\n\n", "")
    if arm == "var":
        context = context.replace("let mut", "var")
    if skill in ("read", "lists"):
        user = generate.bound_prompt(task["source"], task["args"])
    elif skill == "write":
        user = generate.writing_prompt({"task": task["task"]}) + setup["suffix"]
        if task["id"] == "savings":
            user += setup["savings"]
    else:
        user = setup["template"].format(line=task["line"], broken=task["broken"])
    return dict(PLAN["settings"], max_tokens=setup["budget"], messages=[
        {"role": "system", "content": context}, {"role": "user", "content": user}
    ])


def requests():
    for skill, item, original in tasks():
        for arm in ARMS:
            name = key(skill, item) + "/" + arm
            task = paired(skill, item, original, arm)
            yield name, request(skill, task, arm)


def verify():
    for path, digest in PLAN["sha256"].items():
        if sha((HERE / path).read_bytes()) != digest:
            raise ValueError(f"Changed input: {path}")
    training = set()
    for file in PLAN["training"]:
        for row in json.loads((DATA / file).read_bytes()):
            training.update(" ".join(row[k].split()) for k in ("task", "source"))
    seen = set()
    for skill, item, task in tasks():
        for field in ("source", "task"):
            if task.get(field) and " ".join(task[field].split()) in training:
                raise ValueError(f"Training overlap: {item}")
        name = key(skill, item)
        if name in seen:
            raise ValueError(f"Duplicate: {name}")
        seen.add(name)
    pairs = list(requests())
    if sha(pack(pairs)) != PLAN["requests_sha256"]:
        raise ValueError("Requests differ from the frozen plan")
    return pairs


def infer(name, body):
    conn = http.client.HTTPConnection("127.0.0.1", 18437, timeout=240)
    try:
        conn.request("POST", "/v1/chat/completions", pack(body).encode(),
                     {"Content-Type": "application/json"})
        response = conn.getresponse()
        if response.status != 200:
            raise RuntimeError(f"Local model returned HTTP {response.status}")
        result = json.loads(response.read(1024 * 1024))
    finally:
        conn.close()
    answer, = result["choices"]
    usage = result["usage"]
    return {"name": name, "request_sha256": sha(pack(body)),
            "finish": answer["finish_reason"], "text": answer["message"]["content"],
            "usage": {k: usage[k] for k in ("prompt_tokens", "completion_tokens")}}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--generate", type=Path, help="new directory for single-use local replies")
    args = parser.parse_args()
    pairs = verify()
    print(len(pairs), "frozen requests verified", flush=True)
    if args.generate:
        args.generate.mkdir()
        for index, (name, body) in enumerate(pairs):
            record = infer(name, body)
            with (args.generate / f"{index:03}.json").open("x", encoding="utf-8") as out:
                print(pack(record), file=out)
            print(index, name, record["finish"], record["usage"]["completion_tokens"], flush=True)
