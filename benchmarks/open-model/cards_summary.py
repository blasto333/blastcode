"""Audit the short examples or focused guides offline. Never execute a model reply."""
import argparse
from itertools import combinations, pairwise
import json
from pathlib import Path

from labels_records import CARDS, FOCUS
from mixed_summary import reviewed_writing, writing_details
from paired_summary import TOKENS, compare, require, summarize, verify_prompts

HERE = Path(__file__).resolve().parent
MODEL = "qwen2.5-coder-1.5b-instruct"


def study(root, reviews, *, focus=False):
    suite, guides = ("focus", FOCUS) if focus else ("cards", CARDS)
    tasks = json.loads((HERE / (suite + "-writing.json")).read_bytes())
    for task in tasks:
        require(len(task["cases"]) == len({tuple(args) for args, _ in task["cases"]}) == 5, task["id"])
        require(bool(task.get("helper")) == (task["group"] == "helpers"), task["id"])
    reading = [name for name in guides if name.startswith("read-")]
    writing = [name for name in guides if name.startswith("write-")]
    after = [name + "-after" for name in writing]
    models, runs, required = set(), {}, {}
    for name in [*guides, *after]:
        first = name.removesuffix("-after")
        original = first if name != first else None
        run = summarize(root, name, guides[first] + ".txt", models, original, study=suite,
                        named=name in ("read-named", "read-focus", "read-adapter"), reading_details=True)
        require(run["total"] == 32, name)
        if original:
            require(not set(run["edited_ids"]).intersection(runs[first]["compiled_ids"]), name)
            # The saved copies include original usage. Charge the first reply only.
            run.update(dict.fromkeys(TOKENS, 0))
        if name not in reading:
            rows = json.loads((root / (name + ".json")).read_bytes())
            writing_details(rows, run)
            reviewed_writing(tasks, rows, run, required, reviews)
        runs[name] = run
    require(models == {MODEL}, root)
    if focus:
        # Loading the adapter should leave each named input unchanged.
        plain, tuned = [json.loads((root / f"{name}.json").read_bytes())["rows"]
                        for name in ("read-focus", "read-adapter")]
        for left, right in zip(plain, tuned, strict=True):
            require(left["prompt_tokens"] == right["prompt_tokens"], root / "read-adapter" / left["id"])
    if reviews is None:
        return dict(sorted(required.items()))
    require(reviews.keys() == required.keys(), suite + " source reviews")
    pairs = []
    for names in (reading, writing, after):
        pairs.extend(combinations(names, 2) if focus else pairwise(names))
    pairs.extend(zip(writing, after, strict=True))
    if focus:
        pairs.append(("write-public", "write-focus-after"))
    changes = {f"{a} to {b}": compare(runs[a], runs[b]) for a, b in pairs}
    return {"model": MODEL, "runs": runs, "changes": changes}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--focus", action="store_true", help="Audit the focused guides study")
    parser.add_argument("--blasto", type=Path, help="Check named questions with the CLI's standard reading guide")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--reviews", "--review", type=Path)
    mode.add_argument("--review-template", action="store_true",
                      help="For each task and reply hash, enter true or a reason it failed")
    args = parser.parse_args()
    suite = "focus" if args.focus else "cards"
    if args.blasto:
        verify_prompts(args.blasto.resolve(), study=suite)
    path = args.reviews or HERE / (suite + "-review.json")
    reviews = None if args.review_template else json.loads(path.read_bytes())
    if not args.review_template and not isinstance(reviews, dict):
        parser.error("Expected a JSON object of review decisions")
    print(json.dumps(study(args.root, reviews, focus=args.focus), indent=2))
