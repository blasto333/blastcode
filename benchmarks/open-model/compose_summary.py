"""Recompute text and reading results from saved evidence without running replies."""
import argparse
import json
from pathlib import Path

from labels_records import COMPOSE
from mixed_summary import reviewed_writing, writing_details
from paired_summary import compare, require, summarize, verify_prompts

HERE = Path(__file__).resolve().parent
MODEL = "qwen2.5-coder-1.5b-instruct"


def study(root):
    tasks = json.loads((HERE / "compose-writing.json").read_bytes())
    models, runs = set(), {}
    for name, guide in COMPOSE.items():
        run = summarize(root, name, guide + ".txt", models, study="compose",
                        named=name != "read-public", reading_details=True)
        if name.startswith("write-"):
            rows = json.loads((root / (name + ".json")).read_bytes())
            writing_details(rows, run)
            # These tasks do not require specific helper or loop implementations.
            require(not any(t.get("helper") or t.get("loop") for t in tasks), "unexpected source review")
            reviewed_writing(tasks, rows, run, {}, {})
        runs[name] = run
    require(models == {MODEL}, root)
    changes = {}
    for order in (["read-public", "read-named", "read-adapter"],
                  ["write-public", "write-short", "write-text", "write-adapter"]):
        for a, b in zip(order, order[1:]):
            changes[a + " to " + b] = compare(runs[a], runs[b])
    return {"model": MODEL, "runs": runs, "changes": changes}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--blasto", type=Path, help="Check named prompts using the reference programs")
    args = parser.parse_args()
    if args.blasto:
        verify_prompts(args.blasto.resolve(), study="compose")
    print(json.dumps(study(args.root), indent=2))
