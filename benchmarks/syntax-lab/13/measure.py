"""Package frozen answers, protect repairs and evaluate only reviewed copies."""

import argparse
import json
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from isolate import evaluate
from study import ARMS, DATA, HEADER, PLAN, cases, digest, encode, variant, verify

sys.path.insert(0, str(DATA))
from correct import apply_edits


def validate(records, skill):
    expected = {(k, a) for k in PLAN["pairs"] if k.startswith(skill + "/") for a in ARMS}
    for item in records:
        k, a = item["key"], item["arm"]
        expected.remove((k, a))
        if (item["request"] != PLAN["pairs"][k]["requests"][a]
                or not isinstance(item["text"], str) or item["prompt"] <= 0
                or not 0 <= item["completion"] <= PLAN["prompts"][skill]["budget"]):
            raise ValueError((k, a))
    if expected:
        raise ValueError(("Incomplete run", sorted(expected)))


def package(directory, skill):
    records = [json.loads(path.read_bytes()) for path in sorted(directory.glob(skill + "-*.json"))]
    validate(records, skill)
    return "".join(encode(item) + "\n" for item in records)


def repair(row, arm, text):
    """Reassemble a line only if every byte outside the separator is intact."""
    source = row["source"]
    header = HEADER.search(source)
    line = text.removesuffix("\n")
    start = header[1]
    end = header[0][header.start(2) - header.start():]
    if "\n" in line or "\r" in line or not line.startswith(start) or not line.endswith(end):
        return "collateral", None
    middle = line[len(start):-len(end)]
    if middle.strip(" \t") != PLAN["spelling"][arm].strip():
        return "wrong_separator", None
    original = variant(source, arm)
    broken = variant(source, arm, damage=True)
    prefix, suffix = broken.split(start + " ? " + end)
    code = prefix + line + suffix
    return ("exact" if code == original else "spacing"), code


def writing_source(text):
    fence = re.fullmatch(r"```\w*\n(.*)\n```", text.strip(), re.DOTALL)
    return fence[1] if fence else text


def evaluate_copy(cli, row, code, *, suggest):
    inputs, outputs = zip(*cases(row))
    result = evaluate(cli, code, inputs, reviewed=True, suggest=suggest, helper=row.get("helper"))
    evidence = {"sha256": digest(code)}
    if not result["check"]["ok"]:
        evidence["error"] = result["check"]["code"]
        evidence["message"] = result["check"]["message"]
        if result["check"].get("edits"):
            evidence["edits"] = result["check"]["edits"]
        return evidence
    if "helper" in row:
        evidence["signatures"] = sorted(f["signature"] for f in result["doc"]["functions"])
        evidence["called"] = "main" in result["affected"].get("direct_callers", [])
    for name in ("native", "wasi"):
        target = result[name]
        evidence[name] = {k: v for k, v in target.items() if k != "runs"}
        if target["build"]:
            bad = {}
            warnings = {}
            for i, (run, out) in enumerate(zip(target["runs"], outputs, strict=True)):
                if run["status"] or run["stdout"] != out + "\n":
                    bad[str(i)] = run
                elif run["stderr"]:
                    warnings[str(i)] = run["stderr"]
            if warnings:
                evidence[name]["stderr"] = warnings
            evidence[name]["failed"] = bad
            evidence[name]["outputs_sha256"] = digest(encode(target["runs"]))
    return evidence


def corrections(records, runs):
    by_id = {(r["key"], r["arm"]): r for r in records}
    for result in runs:
        key, arm = result["key"], result["arm"]
        evidence = result["first"]
        if evidence.get("edits"):
            code = writing_source(by_id[key, arm]["text"])
            if digest(code) != evidence["sha256"]:
                raise ValueError("Wrong first answer")
            yield key, arm, apply_edits(code, evidence["edits"])


def execute(records, tasks, clis):
    for record in records:
        arm, key = record["arm"], record["key"]
        row, _ = tasks[key]
        if record["finish"] != "stop":
            continue
        writing = key.startswith("writing/")
        if writing:
            code = writing_source(record["text"])
        else:
            status, code = repair(row, arm, record["text"])
            if code is None:
                print(encode(dict(key=key, arm=arm, rejected=status)), flush=True)
                continue
        evidence = evaluate_copy(clis[arm], row, code, suggest=writing)
        print(encode(dict(key=key, arm=arm, first=evidence)), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("skill", choices=PLAN["order"])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--package", type=Path, help="Directory of raw local replies. No execution.")
    mode.add_argument("--inspect", type=Path, help="Print packaged replies and digest. No execution.")
    mode.add_argument("--run", type=Path, help="Packaged JSONL of reviewed writing or repair replies")
    parser.add_argument("--edits-from", type=Path, help="First writing runs to inspect or recheck")
    parser.add_argument("--reviewed-sha256")
    parser.add_argument("--arrow", type=Path)
    parser.add_argument("--colon", type=Path)
    args = parser.parse_args()
    tasks = verify()
    if args.package:
        print(package(args.package, args.skill), end="")
    else:
        raw = (args.inspect or args.run).read_bytes()
        replies = [json.loads(line) for line in raw.splitlines()]
        validate(replies, args.skill)
        if args.edits_from:
            if args.skill != "writing":
                parser.error("Corrections only apply to writing")
            runs = [json.loads(line) for line in args.edits_from.read_bytes().splitlines()]
            copies = list(corrections(replies, runs))
            approval = digest(encode(copies))
            if args.inspect:
                print(encode(copies))
                print("SHA-256", approval)
            else:
                if approval != args.reviewed_sha256 or not args.arrow or not args.colon:
                    parser.error("Supply both CLIs and the digest of reviewed corrected copies")
                clis = {"arrow": args.arrow, "colon": args.colon}
                for key, arm, code in copies:
                    record = evaluate_copy(clis[arm], tasks[key][0], code, suggest=False)
                    print(encode(dict(key=key, arm=arm, corrected=record)))
        elif args.inspect:
            for item in replies:
                print(item["key"], item["arm"], repr(item["text"]))
            print("SHA-256", digest(raw))
        elif (args.skill == "reading" or not args.arrow or not args.colon
              or digest(raw) != args.reviewed_sha256):
            parser.error("Supply both CLIs and the exact digest of reviewed writing or repair replies")
        else:
            execute(replies, tasks, {"arrow": args.arrow, "colon": args.colon})
