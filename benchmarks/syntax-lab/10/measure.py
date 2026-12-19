"""Validate saved answers. Only --reviewed runs accepted programs inside Docker."""
import argparse
import json
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from infer import requests
from plan import HERE, MISSING, cases, damage, dialect, digest, file_hash, inventory


def records():
    lines = (HERE / "records.jsonl").read_text().splitlines()
    for line, (tag, _) in zip(lines, requests(), strict=True):
        rec = json.loads(line)
        if any(rec[k] != v for k, v in tag.items()):
            raise ValueError(f"missing or mismatched record {tag}")
        yield rec


def code(answer):
    text = answer.removesuffix("\n")
    fence = re.fullmatch(r"```(?:blasto)?\n(.*)\n```", text, re.DOTALL)
    return fence[1] if fence else text


def patch(original, arm, reply):
    """Only the missing expression may differ, even within the header."""
    broken = damage(original, arm)
    line, = [s.strip() for s in broken.splitlines() if MISSING in s]
    left, right = line.split(MISSING)
    if ("\n" in reply or not reply.startswith(left) or not reply.endswith(right)
            or MISSING in reply):
        raise ValueError("protected header or reply format")
    [(_, _, lo, hi)] = dialect.bounds(reply, arm)
    if reply[:lo] != left or reply[hi:] != right:
        raise ValueError("protected header")
    return broken.replace(MISSING, reply[lo:hi], 1)


def candidate(rec, row):
    arm = rec["arm"]
    source = code(rec["answer"])
    if rec["skill"] == "repair":
        original = dialect.convert(row["source"], "dots", arm)
        source = patch(original, arm, source)
    return dialect.convert(source, arm, "dots")


def programs(review):
    selected = inventory()[1]
    for rec in records():
        if rec["skill"] == "reading" or rec["finish"] != "stop":
            continue
        key = rec["request"]
        if key in review["unsafe"]:
            continue
        row = selected[rec["id"]][1]
        try:
            source = candidate(rec, row)
        except ValueError:
            continue
        yield rec, source, cases(row)


def checked_review():
    review = json.loads((HERE / "inspection.json").read_text())
    if review["records_sha256"] != file_hash(HERE / "records.jsonl"):
        raise ValueError("predictions changed since inspection")
    return review


def execute(out):
    from isolate import measure
    review = checked_review()
    jobs = list(programs(review))
    with out.open("x") as log:
        for rec, source, inputs in jobs:
            result = measure(source, inputs)
            item = dict(request=rec["request"], source_sha256=digest(source), **result)
            print(json.dumps(item, ensure_ascii=False), file=log, flush=True)
            print(rec["skill"], rec["id"], rec["arm"], result["error"] or "built", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reviewed", action="store_true", required=True,
                        help="I inspected the replies and verified the safety decisions")
    parser.add_argument("--out", type=Path, required=True)
    execute(parser.parse_args().out)
