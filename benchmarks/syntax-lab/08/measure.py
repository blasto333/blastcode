"""Verify trusted pairs or score a reviewed skill at a time in offline containers."""
import argparse
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import isolate
import score
from study import ARMS, LIMIT, convert, digest, pairs, requests, verify


def references(stage):
    count = inputs = 0
    for skill, name, task in pairs(stage):
        if skill == "repair":  # These are the same writing exercises.
            continue
        cases = task["cases"] if skill == "write" else [[task["args"], task["expected"]]]
        for arm in ARMS:
            code = convert(task["source"], "bare", arm)
            row = isolate.evaluate(code, cases)
            if not (row["compiled"] and row["inline_tests"] and row["passed"] == len(cases)):
                raise ValueError((name, arm, row))
            if skill == "write" and score.requirements(task, code, row["functions"]):
                raise ValueError((name, arm, row["functions"]))
        print(name, len(cases), "inputs verified in both arms on both targets", flush=True)
        count += 1
        inputs += len(cases)
    print(count, "pairs,", inputs, "inputs per arm and target")


def checked(stage, skill, data):
    expected = [(key, digest(req)) for key, req in requests(stage) if key[0] == skill]
    rows = [json.loads(line) for line in data.splitlines()]
    if [(tuple(row["key"]), row["request_sha256"]) for row in rows] != expected:
        raise ValueError("missing, duplicated, reordered or mismatched requests")
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stage", choices=["primary", "repeat"])
    parser.add_argument("skill", choices=["references", *LIMIT])
    parser.add_argument("file", nargs="?", type=Path, help="JSONL with one skill only")
    parser.add_argument("--reviewed-sha256", help="Digest of the inspected file for write or repair")
    parser.add_argument("--reviewed-edits", action="store_true",
                        help="Read scored writing records with inspected compiler edits")
    args = parser.parse_args()
    verify()
    if args.skill == "references":
        return references(args.stage)
    if args.reviewed_edits and args.skill != "write":
        parser.error("compiler edits are only for writing")
    data = args.file.read_bytes().decode("utf-8")
    if args.skill != "read" and args.reviewed_sha256 != digest(data):
        parser.error("inspect the replies and supply --reviewed-sha256")
    tasks = {name: task for skill, name, task in pairs(args.stage) if skill == args.skill}
    for reply in checked(args.stage, args.skill, data):
        skill, name, arm = reply["key"]
        if args.reviewed_edits:
            result = reply["result"]
            if "edits" in result:
                if "corrected" in result or result["compiled"]:
                    raise ValueError("only one compiler pass on a failed build")
                copy = score.apply_edits(score.source(reply["text"]), result["edits"])
                result["corrected"] = score.evaluate(tasks[name], arm, copy, reviewed=True)
        else:
            result = score.score(tasks[name], skill, arm, reply, reviewed=True)
        print(json.dumps(dict(reply, result=result), ensure_ascii=False), flush=True)


if __name__ == "__main__":
    main()
