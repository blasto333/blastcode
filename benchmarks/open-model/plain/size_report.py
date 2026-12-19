"""Report saved Blasto scores by reference length, without running answers."""
from collections import Counter, defaultdict
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import audit
import prepare
import stats
import trial


MODELS = {
    "qwen05": ("Qwen2.5-Coder", "0.5B"),
    "qwen15": ("Qwen2.5-Coder", "1.5B"),
    "smol036": ("SmolLM2", "360M"),
    "smol17": ("SmolLM2", "1.7B"),
    "llama1": ("Llama 3.2", "1B"),
    "llama3": ("Llama 3.2", "3B"),
}
BANDS = ("1–4", "5–11", "12–30", "31+")
GUIDES = ("public", "plain", "adapter")


def band(source):
    lines = sum(bool(line.strip()) for line in source.splitlines())
    if not lines:
        raise ValueError("empty reference")
    return BANDS[sum(lines > limit for limit in (4, 11, 30))]


def observations():
    folder = HERE / "evidence"
    saved = json.loads((HERE / "results.json").read_bytes(), object_pairs_hook=prepare.unique)
    audit.require(audit.audit(folder) == saved, "results.json differs from audited evidence")
    # The aggregate audit has no task IDs. Reuse its exact per-task validation,
    # including the optional final newline for reading, on the reviewed groups.
    for group, hashes in json.loads((folder / "reviewed.json").read_bytes()).items():
        def load(kind):
            data = (folder / f"{group}.{kind}.jsonl").read_bytes()
            audit.require(trial.digest(data) == hashes[kind], f"changed {group} {kind}")
            return prepare.decode(data)

        records, sources, edits, runs = map(load, ("records", "sources", "edits", "runs"))
        audit.validate(records, sources, edits, runs, group)
        for row in records:
            if row["skill"] == "read":
                yield row, "read", row["correct"], None
        for run in runs:
            first = run["first"]
            yield run, "write", stats._complete(first), stats._complete(run["after"] or first)


def tally(rows, sizes):
    scores = defaultdict(Counter)
    for row, skill, first, after in rows:
        guide = row["arm"]
        if guide not in GUIDES:
            continue
        family, model = MODELS[row["model"]]
        size = sizes[skill, row["id"]]
        # A family counts each base model's attempt once. An adapter is a
        # separate comparison with its base model on the same questions.
        for label in ([model] if guide == "adapter" else [model, "All"]):
            count = scores[family, label, guide, skill, size]
            count["tasks"] += 1
            count["first"] += first
            if skill == "write":
                count["after"] += after
    return scores


def cell(count):
    if not count:
        return "—"
    first = f"{count['first']}/{count['tasks']}"
    if "after" in count:
        return f"{first} → {count['after']}/{count['tasks']}"
    return first


def report():
    sizes = {(skill, task["id"]): band(task["source"])
             for skill in ("read", "write") for task in trial.tasks(skill)}
    scores = tally(observations(), sizes)
    present = {(skill, size) for (skill, _), size in sizes.items()}
    columns = [(skill, size) for skill in ("read", "write") for size in BANDS
               if (skill, size) in present]
    headings = ["Family", "Model", "Guide"] + [f"{s.title()} {b}" for s, b in columns]
    print("## Blasto scores by nonblank lines in the reference program\n")
    print("Reading counts exact outputs. Writing shows complete programs on the first try "
          "→ after one compiler pass, including unchanged attempts.\n")
    print("| " + " | ".join(headings) + " |")
    print("| --- | --- | --- |" + " ---: |" * len(columns))
    groups = {key[:3] for key in scores}
    order = list(MODELS.values())

    def sort_key(key):
        family, model, guide = key
        rank = len(order) if model == "All" else order.index((family, model))
        return family, rank, GUIDES.index(guide)

    for family, model, guide in sorted(groups, key=sort_key):
        values = [cell(scores.get((family, model, guide, s, b))) for s, b in columns]
        print("| " + " | ".join([family, model, guide, *values]) + " |")
    print("\n**All** combines model attempts within a family and excludes the adapter. "
          "Task types vary by length, so differences cannot be attributed to length alone.")
    missing = [b for b in BANDS if b not in sizes.values()]
    if missing:
        print("\nNo programs in the " + " or ".join(missing) + " line ranges were measured.")


if __name__ == "__main__":
    report()
