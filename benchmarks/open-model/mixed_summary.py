"""Audit the mixed runs offline. Never execute model replies."""
import argparse
from itertools import combinations
import json
from pathlib import Path

from labels_records import MIXED
from paired_summary import compare, require, summarize, verify_prompts

HERE = Path(__file__).resolve().parent


def reviewed_writing(tasks, rows, run, required, reviews):
    # Keep checked_pass as the automatic total. The final IDs also require
    # a finished answer and a manual check of the requested helper or loop.
    passed, rejected = [], {}
    for task, row in zip(tasks, rows, strict=True):
        key = task["id"]
        if not row["checked_pass"] or row["finish"] != "stop":
            continue
        if task.get("helper") or task.get("loop"):
            # Reuse a decision only for the very same task and exact response.
            entry = key + "/" + row["reply_sha256"]
            required[entry] = None
            if reviews is not None:
                verdict = reviews.get(entry)
                if verdict is not True:
                    require(isinstance(verdict, str) and verdict.strip(), entry)
                    rejected[key] = verdict
                    continue
        passed.append(key)
    groups = sorted({t["group"] for t in tasks})
    run["correct_by_group"] = {
        group: sum(t["id"] in passed for t in tasks if t["group"] == group) for group in groups
    }
    run.update(correct_ids=passed, review_failures=rejected, complete=len(passed))


def study(root, reviews):
    tasks = json.loads((HERE / "mixed-writing.json").read_bytes())
    models, runs, pairs, required = set(), {}, [], {}
    for first, guide in MIXED.items():
        reading = first.startswith("read-")
        for name in [first] if reading else [first, first + "-after"]:
            original = first if name != first else None
            run = summarize(root, name, guide + ".txt", models, original,
                            study="mixed", named=first != "read-baseline")
            if original:
                require(not set(run["edited_ids"]).intersection(runs[first]["compiled_ids"]), root / name)
                pairs.append((first, name))
            if not reading:
                rows = json.loads((root / (name + ".json")).read_bytes())
                run["unfinished_ids"] = [row["id"] for row in rows if row["finish"] != "stop"]
                reviewed_writing(tasks, rows, run, required, reviews)
            runs[name] = run
    require(len(models) == 1, root)
    if reviews is None:
        return dict(sorted(required.items()))
    require(reviews.keys() == required.keys(), "mixed source reviews")
    for names in (["read-baseline", "read-named", "read-adapter"],
                  ["write-baseline", "write-short", "write-adapter"],
                  ["write-baseline-after", "write-short-after", "write-adapter-after"]):
        pairs.extend(combinations(names, 2))
    changes = {f"{a} to {b}": compare(runs[a], runs[b]) for a, b in pairs}
    return {"model": models.pop(), "runs": runs, "changes": changes}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--blasto", type=Path, help="Verify the CLI reproduces all named reading prompts")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--review", type=Path, default=HERE / "mixed-review.json")
    mode.add_argument("--review-template", action="store_true",
                      help="For each listed task and reply hash, enter true or a reason it failed")
    args = parser.parse_args()
    if args.blasto:
        verify_prompts(args.blasto.resolve(), study="mixed")
    reviews = None if args.review_template else json.loads(args.review.read_bytes())
    print(json.dumps(study(args.root, reviews), indent=2))
