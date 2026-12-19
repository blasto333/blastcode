"""Materialize reviewed programs on disposable offline filesystems only."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from study import ROOT, damage, digest, exercises, requests
from span import evaluate, locate


def cases(row):
    return row["cases"] if "cases" in row else [[row["args"], row["expected"]]]


def code(answer):
    text = answer.strip()
    fence = re.fullmatch(r"```(?:blasto)?[ \t]*\r?\n(.*?)\r?\n```", text, re.DOTALL)
    return fence[1].strip() if fence else text


def declarations(src):
    """Ignore quoted examples and line comments when checking declarations."""
    return re.sub(r'"""[\s\S]*?"""|"(?:[^"\\]|\\.)*"|//[^\r\n]*', ' ', src)


def submitted_test(src):
    # A top-level test can follow a closing brace on the same line.
    return re.search(r"\btest\b", declarations(src)) is not None


def validated(stage, records):
    for (key, arm, request), record in zip(requests(stage), records, strict=True):
        if (record["id"], record["arm"], record["request"]) != (key, arm, digest(request)):
            raise ValueError(f"unexpected record for {key}/{arm}")
        if not (record["prompt"] > 0 and 0 <= record["completion"] <= request["max_tokens"]):
            raise ValueError("invalid token counts")
        yield record


def proposal(record, row):
    src = code(record["answer"])
    if record["id"].startswith("repair/"):
        gate = evaluate(damage(row), record["arm"], src)
    elif not src or submitted_test(src):
        gate = dict(candidate=None, collateral=False, reason="empty or tests")
    else:
        gate = dict(candidate=src, collateral=False, reason="first answer")
    if record["finish"] != "stop":
        gate.update(candidate=None, reason="unfinished")
    return gate


def edited(source, edits):
    data = source.encode()
    cursor = 0
    out = bytearray()
    for edit in sorted(edits, key=lambda e: e["start"]):
        start, end = edit["start"], edit["end"]
        if not cursor <= start < end <= len(data):
            raise ValueError("invalid or overlapping edit")
        out.extend(data[cursor:start])
        out.extend(edit["replace"].encode())
        cursor = end
    return (out + data[cursor:]).decode()


def run(job):
    key, arm, source, row = job
    request = dict(source=source, args=[args for args, _ in cases(row)])
    data = subprocess.check_output([sys.executable, "-I", HERE/"box.py", "run"], cwd=ROOT,
                                   input=json.dumps(request).encode(), timeout=115)
    return dict(id=key, arm=arm, source=digest(source), **json.loads(data))


def jobs(stage, inputs):
    plan = json.loads((HERE/"protocol.json").read_bytes())
    tasks = {k: row for k, _, _, _, row in exercises()}
    for item in plan["items"]:
        row = tasks[item["id"]]
        if item["source_sha256"] != digest(row["source"]) or item["behavior_sha256"] != digest(cases(row)):
            raise ValueError("exercise changed")
        if item["stage"] != "controls" and list(locate(damage(row))) != item["region"]:
            raise ValueError("unexpected expression range")
    if stage == "references":
        for key, row in tasks.items():
            yield key, "reference", row["source"], row
        return
    answers = [json.loads(line) for line in inputs[0].read_text().splitlines()]
    corrections = stage == "corrections"
    if corrections:
        runs = {(r["id"], r["arm"]): r for r in map(json.loads, inputs[1].read_text().splitlines())}
    for record in validated("controls" if corrections else stage, answers):
        key, arm = record["id"], record["arm"]
        if key.startswith("reading/"):
            continue
        row = tasks[key]
        source = proposal(record, row)["candidate"]
        if source is None:
            continue
        if corrections:
            old = runs[key, arm]
            if old["check"] or not old["edits"]:
                continue
            if digest(source) != old["source"]:
                raise ValueError("different first answer")
            source = edited(source, old["edits"])
        yield key, arm, source, row


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stage", choices=["references", "primary", "controls", "repeat", "corrections"])
    parser.add_argument("inputs", nargs="*", type=Path)
    parser.add_argument("--reviewed", help="digest of inspected job list, required for execution")
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    batch = list(jobs(args.stage, args.inputs))
    fingerprint = digest([(k, a, s, cases(r)) for k, a, s, r in batch])
    if not args.reviewed:
        for key, arm, src, _ in batch:
            print(key, arm, src, sep="\n")
        print("Review digest", fingerprint)
        return
    if args.reviewed != fingerprint or not args.out:
        parser.error("check reviewed programs, inputs and output path")
    with args.out.open("x") as out, ThreadPoolExecutor(max_workers=2) as pool:
        for result in pool.map(run, batch):
            print(json.dumps(result, ensure_ascii=False), file=out, flush=True)


if __name__ == "__main__":
    main()
