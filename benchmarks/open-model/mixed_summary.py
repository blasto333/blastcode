"""Audit the mixed runs offline. Never execute model replies."""
import argparse
from itertools import combinations
import json
from pathlib import Path

from labels_records import INPUTS, MIXED, MIXED_PLAIN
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


def writing_details(rows, run):
    run["params_match"] = sum(row["compiled"] and row["params_match"] for row in rows)
    run["inline_tests_present"] = sum("inline_tests" in row for row in rows)
    run["inline_tests_passed"] = sum(row.get("inline_tests", False) for row in rows)


def input_study(root, reviews):
    tasks = json.loads((HERE / "header-writing.json").read_bytes())
    expected = {"smol": "smollm2-1.7b-instruct", "qwen": "qwen2.5-coder-1.5b-instruct"}
    runs, required = {}, {}
    for name in INPUTS:
        family, variant = name.split("-")
        models = set()
        run = summarize(root, name, "short-v3.txt", models, study="header", header=variant == "header")
        require(models == {expected[family]}, name)
        rows = json.loads((root / (name + ".json")).read_bytes())
        writing_details(rows, run)
        reviewed_writing(tasks, rows, run, required, reviews)
        runs[name] = run
    if reviews is None:
        return dict(sorted(required.items()))
    require(reviews.keys() == required.keys(), "input source reviews")
    changes = {key: compare(runs[key + "-base"], runs[key + "-header"]) for key in expected}
    return {"models": expected, "runs": runs, "changes": changes}


def study(root, reviews, *, plain=False, model=None):
    guides = MIXED_PLAIN if plain else MIXED
    tasks = json.loads((HERE / "mixed-writing.json").read_bytes())
    models, runs, pairs, required = set(), {}, [], {}
    for first, guide in guides.items():
        reading = first.startswith("read-")
        for name in [first] if reading else [first, first + "-after"]:
            original = first if name != first else None
            run = summarize(root, name, guide + ".txt", models, original,
                            study="mixed", named=first != "read-baseline", reading_details=plain)
            if original:
                require(not set(run["edited_ids"]).intersection(runs[first]["compiled_ids"]), root / name)
                pairs.append((first, name))
            if not reading:
                rows = json.loads((root / (name + ".json")).read_bytes())
                if plain:
                    writing_details(rows, run)
                reviewed_writing(tasks, rows, run, required, reviews)
            runs[name] = run
    if plain and model is None:
        model = "smollm2-1.7b-instruct"
    require(len(models) == 1 and (model is None or models == {model}), root)
    if reviews is None:
        return dict(sorted(required.items()))
    require(reviews.keys() == required.keys(), "mixed source reviews")
    for names in (["read-baseline", "read-named", "read-adapter"],
                  ["write-baseline", "write-short", "write-adapter"],
                  ["write-baseline-after", "write-short-after", "write-adapter-after"]):
        pairs.extend(combinations([name for name in names if name in runs], 2))
    changes = {f"{a} to {b}": compare(runs[a], runs[b]) for a, b in pairs}
    return {"model": models.pop(), "runs": runs, "changes": changes}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--blasto", type=Path, help="Verify the CLI reproduces all named reading prompts")
    suite = parser.add_mutually_exclusive_group()
    suite.add_argument("--inputs", action="store_true", help="Compare requests with and without a typed opening line")
    suite.add_argument("--plain", action="store_true", help="Compare two guides per skill without an adapter")
    parser.add_argument("--model", help="Require this exact model ID (default for --plain is smollm2-1.7b-instruct)")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--review", type=Path)
    mode.add_argument("--review-template", action="store_true",
                      help="For each listed task and reply hash, enter true or a reason it failed")
    args = parser.parse_args()
    if args.inputs and (args.blasto or args.model):
        parser.error("--inputs uses two fixed models and has no reading tasks")
    if args.blasto:
        verify_prompts(args.blasto.resolve(), study="mixed")
    prefix = "header" if args.inputs else "smol" if args.plain else "mixed"
    path = args.review or HERE / (prefix + "-review.json")
    reviews = None if args.review_template else json.loads(path.read_bytes())
    if not args.review_template and not isinstance(reviews, dict):
        parser.error("Expected a JSON object of review decisions")
    result = (input_study(args.root, reviews) if args.inputs else
              study(args.root, reviews, plain=args.plain, model=args.model))
    print(json.dumps(result, indent=2))
