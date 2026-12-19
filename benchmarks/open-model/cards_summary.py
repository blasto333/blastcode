"""Audit the short examples study offline. Never execute a model reply."""
import argparse
from itertools import pairwise
import json
from pathlib import Path

from labels_records import CARDS
from mixed_summary import reviewed_writing, writing_details
from paired_summary import TOKENS, compare, require, summarize, verify_prompts

HERE = Path(__file__).resolve().parent
MODEL = "qwen2.5-coder-1.5b-instruct"


def study(root, reviews):
    tasks = json.loads((HERE / "cards-writing.json").read_bytes())
    for task in tasks:
        require(len(task["cases"]) == len({tuple(args) for args, _ in task["cases"]}) == 5, task["id"])
        require(bool(task.get("helper")) == (task["group"] == "helpers"), task["id"])
    reading = [name for name in CARDS if name.startswith("read-")]
    writing = [name for name in CARDS if name.startswith("write-")]
    after = [name + "-after" for name in writing]
    models, runs, required = set(), {}, {}
    for name in [*CARDS, *after]:
        first = name.removesuffix("-after")
        original = first if name != first else None
        run = summarize(root, name, CARDS[first] + ".txt", models, original, study="cards",
                        named=name in ("read-named", "read-adapter"), reading_details=True)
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
    if reviews is None:
        return dict(sorted(required.items()))
    require(reviews.keys() == required.keys(), "cards source reviews")
    pairs = [*pairwise(reading), *pairwise(writing), *pairwise(after), *zip(writing, after, strict=True)]
    changes = {f"{a} to {b}": compare(runs[a], runs[b]) for a, b in pairs}
    return {"model": MODEL, "runs": runs, "changes": changes}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--blasto", type=Path, help="Verify the CLI reproduces all named reading prompts")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--reviews", "--review", type=Path, default=HERE / "cards-review.json")
    mode.add_argument("--review-template", action="store_true",
                      help="For each task and reply hash, enter true or a reason it failed")
    args = parser.parse_args()
    if args.blasto:
        verify_prompts(args.blasto.resolve(), study="cards")
    reviews = None if args.review_template else json.loads(args.reviews.read_bytes())
    if not args.review_template and not isinstance(reviews, dict):
        parser.error("Expected a JSON object of review decisions")
    print(json.dumps(study(args.root, reviews), indent=2))
