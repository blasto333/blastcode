"""Compare ways to specify spaces. Audit replies offline without executing them."""
import argparse
import json
from pathlib import Path

from labels_records import SPACING
from paired_summary import compare, require, summarize


def study(root):
    tasks = json.loads(Path(__file__).with_name("spacing-writing.json").read_bytes())
    groups = sorted({task["group"] for task in tasks})
    models, runs, pairs = set(), {}, []
    for first in SPACING:
        for name in (first, first + "-after", first + "-preview"):
            original = first if name != first else None
            run = summarize(root, name, "text-v2.txt", models, original,
                            study="spacing", literal=first.startswith("literal"))
            run["correct_by_group"] = {
                group: sum(t["id"] in run["correct_ids"] for t in tasks if t["group"] == group)
                for group in groups
            }
            if original:
                require(not set(run["edited_ids"]).intersection(runs[first]["compiled_ids"]), root / name)
                pairs.append((first, name))
            runs[name] = run
        pairs.append((first + "-after", first + "-preview"))
    for suffix in ("", "-after", "-preview"):
        for variant in ("", "-adapter"):
            pairs.append(("separate" + variant + suffix, "literal" + variant + suffix))
        for prompt in ("separate", "literal"):
            pairs.append((prompt + suffix, prompt + "-adapter" + suffix))
    require(len(models) == 1, root)
    changes = {f"{a} to {b}": compare(runs[a], runs[b]) for a, b in pairs}
    return {"model": models.pop(), "runs": runs, "changes": changes}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    print(json.dumps(study(parser.parse_args().root), indent=2))
