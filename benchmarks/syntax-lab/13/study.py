"""Reconstruct the frozen pairs and optionally collect single-turn localhost answers."""

import argparse
import hashlib
import http.client
import json
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
DATA = HERE.parents[1] / "open-model"
PLAN = json.loads((HERE / "protocol.json").read_bytes())
ARMS = ("arrow", "colon")
# Only the pinned, single-line declarations used in the data and card.
HEADER = re.compile(
    r"^(fn [a-z_]\w*(?:\.[a-z_]\w*)?\([\w:, \[\]]*\)) -> (\w+)( !pure)? \{$", re.M
)


def digest(data):
    if isinstance(data, str):
        data = data.encode()
    return hashlib.sha256(data).hexdigest()


def encode(obj):
    return json.dumps(obj, ensure_ascii=False, sort_keys=True, separators=(",", ":"))


def variant(source, arm, damage=False):
    """Never translate a model answer or accept arbitrary user code."""
    headers = list(HEADER.finditer(source))
    if not headers or source.count("->") != len(headers) or '"""' in source or "/*" in source:
        raise ValueError("ambiguous or absent result header")
    if arm not in ARMS:
        raise ValueError(arm)
    for match in reversed(headers):
        separator = " ? " if damage and match is headers[0] else PLAN["spelling"][arm]
        source = source[:match.end(1)] + separator + source[match.start(2):]
    return source


def bound(source, args):
    # Same named inputs as open-model/generate.py bound_prompt.
    params = source.split("fn main(")[1].split(")")[0].split(",")
    lines = [source.rstrip()]
    for param, arg in zip(params, args, strict=True):
        name, ty = param.strip().split(": ")
        lines.append(name + " = " + (encode(arg) if ty == "str" else arg))
    return "\n".join(lines) + "\nOutput:"


def request(skill, row, arm):
    settings = PLAN["prompts"][skill]
    system = (DATA / settings["context"]).read_text(encoding="utf-8")
    if skill == "reading":
        user = bound(variant(row["source"], arm), row["args"])
    else:
        if skill == "repair":
            system = system[system.index("For a helper,"):system.index("Text functions")]
            content = variant(row["source"], arm, damage=True)
        else:
            content = row["task"]
        system = variant(system, arm)
        user = settings["prefix"] + content
    return dict(PLAN["generation"], max_tokens=settings["budget"], messages=[
        {"role": "system", "content": system}, {"role": "user", "content": user}
    ])


def cases(row):
    if "cases" in row:
        return row["cases"]
    return [[row["args"], row["expected"]]]


def inventory():
    training = [*DATA.glob("*train.json"), *DATA.glob("training-v2/*/*.json")]
    examples = [r for path in training for r in json.loads(path.read_bytes())]
    seen = {r[k].strip() for r in examples for k in ("source", "task")}
    if len(examples) != 496:
        raise ValueError("training inventory changed")
    records = {}
    for skill in ("reading", "writing"):
        for suite, file in PLAN["files"][skill].items():
            rows = [r for r in json.loads((DATA / file).read_bytes()) if r["group"] == "helpers"]
            if len(rows) != 8:
                raise ValueError(file)
            for row, family in zip(rows, PLAN["families"][skill][suite], strict=True):
                for key in ("source", "task"):
                    if key in row:
                        value = row[key].strip()
                        if value in seen:
                            raise ValueError("duplicate or training overlap")
                        seen.add(value)
                if row.get("loop") or (skill == "writing" and not row.get("helper")):
                    raise ValueError(row["id"])
                name = suite + "/" + row["id"]
                for use in (("reading", "repair") if skill == "reading" else ("writing",)):
                    records[use + "/" + name] = (row, family)
    if len(records) != 96:
        raise ValueError("unexpected inventory")
    return records


def manifest(records):
    items = {}
    for key, (row, family) in records.items():
        skill = key.split("/")[0]
        items[key] = dict(family=family, result=HEADER.search(row["source"])[2],
                          source=digest(row["source"]), expected=digest(encode(cases(row))),
                          requests={a: digest(encode(request(skill, row, a))) for a in ARMS})
    return items


def verify():
    for name, expected in PLAN["sha256"].items():
        if digest((HERE / name).read_bytes()) != expected:
            raise ValueError("changed file " + name)
    records = inventory()
    if manifest(records) != PLAN["pairs"]:
        raise ValueError("pair does not match freeze")
    return records


def collect(directory, records):
    directory.mkdir(exist_ok=True)
    for skill in PLAN["order"]:
        pairs = [(k, r) for k, (r, _) in records.items() if k.startswith(skill + "/")]
        for i, (key, row) in enumerate(pairs):
            for arm in ARMS[::1 if i % 2 == 0 else -1]:
                file = directory / (key.replace("/", "-") + "-" + arm + ".json")
                prompt = encode(request(skill, row, arm))
                if file.exists():
                    previous = json.loads(file.read_bytes())
                    if previous["request"] != digest(prompt):
                        raise ValueError(file)
                    continue
                with file.open("x", encoding="utf-8") as output:
                    conn = http.client.HTTPConnection("127.0.0.1", 18437, timeout=240)
                    try:
                        conn.request("POST", "/v1/chat/completions", prompt.encode(),
                                     {"Content-Type": "application/json"})
                        response = conn.getresponse()
                        if response.status != 200:
                            raise RuntimeError(response.status)
                        result = json.loads(response.read(1024 * 1024))
                    finally:
                        conn.close()
                    answer, = result["choices"]
                    usage = result["usage"]
                    record = dict(key=key, arm=arm, request=digest(prompt),
                                  text=answer["message"]["content"], finish=answer["finish_reason"],
                                  prompt=usage["prompt_tokens"], completion=usage["completion_tokens"])
                    output.write(encode(record) + "\n")
                    print(key, arm, record["finish"], record["completion"], flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--collect", type=Path, help="Opt in to one local run in a fresh directory")
    options = parser.parse_args()
    frozen = verify()
    print("Verified", len(frozen), "pairs")
    if options.collect:
        collect(options.collect, frozen)
