"""Inventory existing exercises by print syntax, without reading model outputs."""

import argparse
import hashlib
import json
from pathlib import Path
import re


SNAPSHOT = "900e0cbce6f309ec62406faf692cfc38e03b9f2a"
BENCH = Path("benchmarks/open-model")
READING = (
    "blind-reading.json", "cards-reading.json", "compose-reading.json",
    "focus-reading.json", "fresh-reading.json", "fresh-reading-v2/reading.json",
    "labels-reading.json", "mixed-reading.json", "paired-reading.json", "reading.json",
)
WRITING = (
    "blind-writing.json", "cards-writing.json", "compose-writing.json",
    "focus-writing.json", "fresh-writing.json", "fresh-writing-v2/tasks.json",
    "header-writing.json", "holdout.json", "labels-writing.json", "mixed-writing.json",
    "paired-writing.json", "print-writing.json", "probes.json", "spacing-writing.json",
    "tasks.json", "text-transfer.json", "text-writing.json",
)
TRAINING = (
    "focus-train.json", "read-train.json", "text-train.json", "train.json",
    "training-v2/helpers/decisions.json", "training-v2/helpers/namespaces.json",
    "training-v2/helpers/pure.json", "training-v2/helpers/text.json",
    "training-v2/loops/read-train.json",
)

# Every matched site in the pinned data is an ordinary statement on one line.
# This expression is for the fixed corpus inventory, not for scoring model source.
LITERAL_PART = r'(?:[^"\\{}\r\n]|\\[nrt"\\])'
SIMPLE_NAME = r"[A-Za-z_][A-Za-z_0-9]*"
TARGET = re.compile(
    rf'^[ \t]*print[ \t]*\([ \t]*"{LITERAL_PART}+"[ \t]*,'
    rf"[ \t]*{SIMPLE_NAME}[ \t]*\)[ \t]*;?[ \t]*(?://.*)?$"
)
OTHER_PRINT = re.compile(
    rf'^[ \t]*print[ \t]*\([ \t]*(?:"{LITERAL_PART}*"|{SIMPLE_NAME})[ \t]*,'
)

# Related print jobs count as one family for interpreting replication.
FAMILIES = {
    "two-labels": (
        "cards-reading/postcard", "cards-writing/timetable", "focus-writing/wardrobe",
        "fresh-writing-v2/flashcard",
    ),
    "lines-in-loop": (
        "cards-reading/photos", "compose-reading/drumroll", "compose-reading/mealprep",
        "focus-reading/flowers",
    ),
    "loop-accumulator": ("mixed-reading/tips",),
    "choice-and-label": (
        "compose-reading/lockerkey", "focus-reading/locker", "fresh-reading-v2/earbuds",
        "fresh-reading-v2/nursedesk", "mixed-reading/parcel", "mixed-reading/rental",
    ),
    "arithmetic-and-label": (
        "cards-writing/inventory", "compose-reading/cushions", "focus-writing/backlog",
        "fresh-reading-v2/pancakes", "mixed-reading/choir",
    ),
    "transformed-text": ("labels-reading/handle", "labels-reading/parcel"),
    "uppercase-and-label": ("cards-writing/supper", "focus-writing/playbill"),
    "plain-line-and-label": (
        "cards-writing/boarding", "cards-writing/locker", "mixed-writing/byline",
    ),
}


def sha256(content):
    return hashlib.sha256(content).hexdigest()


def row_hash(row):
    canonical = json.dumps(row, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
    return sha256(canonical.encode("utf-8"))


def corpus_key(file, task_id):
    path = Path(file)
    suite = path.parent.name if path.parent != Path(".") else path.stem
    return f"{suite}/{task_id}"


def inventory(root):
    families = {key: family for family, keys in FAMILIES.items() for key in keys}
    corpora = []
    selected = {"reading": [], "writing": [], "repair": []}
    training_sources = set()
    selected_sources = set()
    for kind, paths in (("training", TRAINING), ("reading", READING), ("writing", WRITING)):
        for file in paths:
            path = BENCH / file
            content = (root / path).read_bytes()
            rows = json.loads(content)
            corpus = {
                "path": path.as_posix(), "kind": kind, "sha256": sha256(content),
                "rows": len(rows), "eligible": 0, "excluded": {},
            }
            for row in rows:
                source = row.get("source", "")
                lines = source.split("\n")
                targets = [number for number, line in enumerate(lines, 1) if TARGET.fullmatch(line)]
                if kind == "training":
                    training_sources.add(source.strip())
                    reason = "training_row"
                    corpus["eligible"] += bool(targets)
                elif not source:
                    reason = "no_reference_source"
                elif not targets:
                    reason = (
                        "other_print_shape" if any(OTHER_PRINT.match(line) for line in lines)
                        else "no_target_site"
                    )
                elif source.strip() in training_sources:
                    reason = "training_source_overlap"
                elif source.strip() in selected_sources:
                    reason = "duplicate_evaluation_source"
                else:
                    key = corpus_key(file, row["id"])
                    record = {
                        "key": key, "path": path.as_posix(), "id": row["id"],
                        "family": families.pop(key), "source_sha256": sha256(source.encode("utf-8")),
                        "row_sha256": row_hash(row), "target_lines": targets,
                        "saved_inputs": len(row["cases"]) if kind == "writing" else 1,
                    }
                    selected[kind].append(record)
                    if kind == "writing":
                        selected["repair"].append({**record, "target_lines": targets[:1]})
                    selected_sources.add(source.strip())
                    corpus["eligible"] += 1
                    continue
                exclusions = corpus["excluded"]
                exclusions[reason] = exclusions.get(reason, 0) + 1
            corpora.append(corpus)
    if families:
        raise ValueError(f"Declared evaluation keys absent from snapshot: {sorted(families)}")
    return {
        "snapshot": SNAPSHOT,
        "scope": 'print("nonempty brace-free ordinary literal prefix", simple_ascii_name)',
        "corpora": corpora,
        "selected": selected,
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("snapshot", type=Path, help="repository checkout at the pinned snapshot")
    args = parser.parse_args()
    print(json.dumps(inventory(args.snapshot), ensure_ascii=False, indent=2))
