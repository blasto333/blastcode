"""Score inspected answers in two passes. Never modify or run a protected edit."""
import argparse
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from infer import completions
from measure import restored_word, run_program
from study import ARMS, INDEX, cases, sha, source
from score import source as extract
from correct import apply_edits


def matches(text, want):
    return want is not None and text in (want, want + "\n")


def first_pass(clis, path, audit):
    if sha(path.read_bytes()) != audit["records_sha256"]:
        raise ValueError("Inspect these replies before scoring")
    tasks = cases()
    for answer in completions(path):
        skill, name, arm = (answer[k] for k in ("skill", "id", "arm"))
        _, task = tasks[skill][name]
        stopped = answer["finish"] == "stop"
        text = answer["text"]
        row = dict(skill=skill, id=name, arm=arm)
        if skill == "reading":
            row["success"] = stopped and matches(text, task["expected"])
            row["index"] = stopped and matches(text, INDEX[name]) if name in INDEX else None
        else:
            key = f"{skill}/{name}/{arm}"
            row["index"] = key in audit["index"]
            code = extract(text)
            if skill == "repair":
                clean = source(task, arm)
                row["raw_exact"] = stopped and text == clean
                row["extracted_exact"] = stopped and code == clean
                row["word"] = restored_word(code, clean, arm)
                row["scope"] = row["word"] == arm
            else:
                row["loop"] = key in audit["value_traversal"]
            row["success"] = False
            if not stopped or key in audit["skip"] or not row.get("scope", True):
                reason = "wrong connector" if row.get("word") else "protected text changed"
                row["skipped"] = "unfinished" if not stopped else audit["skip"].get(key, reason)
            else:
                outcome = run_program(clis[arm], code, task, suggest=skill == "writing")
                row["first"] = outcome
                row["success"] = complete(outcome, row.get("loop", True))
                if "edits" in outcome:
                    row["copy"] = apply_edits(code, outcome["edits"])
        yield row


def complete(run, loop):
    return run["built"] and run["outputs"] and run["signature"] and run.get("tests", True) and loop


def second_pass(clis, path, audit):
    if sha(path.read_bytes()) != audit["first_sha256"]:
        raise ValueError("Inspect the compiler edits before scoring")
    tasks = cases()["writing"]
    for line in path.read_text().splitlines():
        row = json.loads(line)
        if row["skill"] == "writing":
            row["after"] = row["success"]
            if "copy" in row:
                name, arm = row["id"], row["arm"]
                key = f"writing/{name}/{arm}"
                if key in audit["approved_copies"]:
                    row["corrected"] = run_program(clis[arm], row["copy"], tasks[name][1])
                    row["after"] = complete(row["corrected"], key in audit["copy_value_traversal"])
        yield row


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stock", type=Path)
    parser.add_argument("experimental", type=Path)
    parser.add_argument("inspection", type=Path)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--reviewed-replies", type=Path)
    mode.add_argument("--reviewed-copies", type=Path)
    args = parser.parse_args()
    clis = dict(zip(ARMS, (args.stock, args.experimental)))
    audit = json.loads(args.inspection.read_bytes())
    results = (first_pass(clis, args.reviewed_replies, audit) if args.reviewed_replies else
               second_pass(clis, args.reviewed_copies, audit))
    for row in results:
        print(json.dumps(row, ensure_ascii=False), flush=True)
