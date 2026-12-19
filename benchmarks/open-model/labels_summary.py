"""Audit the label and decision trials offline. Never execute a model reply."""
import argparse
import json
from pathlib import Path

from paired_summary import compare, require, summarize, verify_prompts


def study(root):
    models, runs, pairs = set(), {}, []

    def collect(name, guide, original=None):
        run = summarize(root, name, guide, models, original, study="labels",
                        named=name in ("read-named", "read-adapter"),
                        quote=(original or name) == "write-quoted")
        if original:
            edits = set(run["edited_ids"])
            require(not edits.intersection(runs[original]["compiled_ids"]), root / name)
            pairs.append((original, name))
        runs[name] = run

    collect("read-baseline", "labels-public.txt")
    collect("read-named", "reading.txt")
    collect("read-adapter", "reading.txt")
    pairs.extend([("read-baseline", "read-named"), ("read-named", "read-adapter")])
    for key in ("baseline", "guide", "quoted"):
        name = "write-" + key
        guide = "labels-public.txt" if key == "baseline" else "text-v2.txt"
        collect(name, guide)
        for version in ("before", "after"):
            collect(name + "-" + version, guide, original=name)
        pairs.append((name + "-before", name + "-after"))
    collect("write-adapter", "text-v2.txt")
    pairs.append(("write-guide", "write-adapter"))
    for suffix in ("", "-before", "-after"):
        pairs.append(("write-baseline" + suffix, "write-guide" + suffix))
        pairs.append(("write-guide" + suffix, "write-quoted" + suffix))
    require(len(models) == 1, root)
    changes = {f"{a} to {b}": compare(runs[a], runs[b]) for a, b in pairs}
    return {"model": models.pop(), "runs": runs, "changes": changes}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--blasto", type=Path, help="Verify the CLI reproduces all named reading prompts")
    args = parser.parse_args()
    if args.blasto:
        verify_prompts(args.blasto.resolve(), study="labels")
    print(json.dumps(study(args.root), indent=2))
