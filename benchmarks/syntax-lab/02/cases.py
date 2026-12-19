"""Freeze existing Syntax 02 exercises without reading past scores or calling a model."""

import argparse
from collections import Counter
from functools import cache
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SNAPSHOT = "900e0cbce6f309ec62406faf692cfc38e03b9f2a"
TEXT_OPERATIONS = {
    "bytes", "chars", "contains", "ends_with", "join", "lower", "repeat",
    "replace", "slice", "split", "starts_with", "strip_prefix", "strip_suffix",
    "trim", "upper",
}
SOURCE_TOKENS = re.compile(
    r'"(?:[^"\\]|\\.)*"|//[^\n]*|/\*[\s\S]*?\*/|\btext\.([a-z_]+)\s*\('
)
REPAIR_NAME = "missing_text_operation"

# Include formatting and comparisons, multi-input tasks, chains, helper calls,
# loops, lists, and Unicode where suitable rows already exist.
READING = {
    "labels-reading.json": "locker handle parcel trail paint train audio ribbon rhyme".split(),
    "focus-reading.json": "tunnel poster suitcase crossword stamp album locker medal flight".split(),
    "mixed-reading.json": "filename calendar market directory find shelves palette rail".split(),
    "compose-reading.json": "theaterstub pantryshelf cheer phonememo".split(),
    "fresh-reading-v2/reading.json": ["pinata"],
    "blind-reading.json": ["typeface"],
}
WRITING = {
    "text-writing.json": (
        "payload caption banner padding ticker preview route lookup substitution "
        "directory archive alias initials mask overhead rotation"
    ).split(),
    "text-transfer.json": (
        "dial border pathcode bin initial mailbox lettering topic weight route audit proof"
    ).split(),
    "blind-writing.json": ["fields"],
    "focus-writing.json": ["birdcall", "fabric"],
    "cards-writing.json": ["notes"],
}

# Pick one uniquely occurring operation for each repair. The model sees the
# original requirement and a copy with just this operation name replaced.
REPAIR = {
    "blind-writing.json": {
        "length": "bytes", "photo": "lower", "preview": "slice", "divider": "repeat",
        "tally": "split",
    },
    "cards-writing.json": {
        "parcel": "trim", "jersey": "upper", "track": "replace", "folder": "replace",
        "stamp": "trim", "supper": "upper", "proof": "replace", "nickname": "lower",
        "pictures": "ends_with", "diet": "contains", "headline": "upper",
    },
    "compose-writing.json": {
        "yarnbin": "lower", "radiocall": "upper", "lunchcard": "trim", "plantnotes": "lower",
    },
    "mixed-writing.json": {"surnames": "upper", "signlength": "chars"},
    "paired-writing.json": {
        "substitute": "replace", "handle": "starts_with", "caption": "replace", "cafe": "trim",
        "weave": "repeat", "menu": "contains", "contact": "join",
    },
    "fresh-writing-v2/tasks.json": {
        "billboard": "replace", "crossword": "chars", "birdcall": "join",
    },
}
TRAINING = (
    "train.json", "text-train.json", "read-train.json", "focus-train.json",
    "training-v2/loops/read-train.json", "training-v2/helpers/text.json",
    "training-v2/helpers/namespaces.json", "training-v2/helpers/decisions.json",
    "training-v2/helpers/pure.json",
)
EXPLICIT_MAIN_NAMES = {
    "blind-writing.json", "cards-writing.json", "focus-writing.json", "fresh-writing-v2/tasks.json",
}


def json_bytes(value):
    return (json.dumps(value, ensure_ascii=False, indent=2, sort_keys=True) + "\n").encode()


def digest(value):
    return sha256(value).hexdigest()


@cache
def load_suite(file):
    path = f"benchmarks/open-model/{file}"
    contents = subprocess.check_output(["git", "show", f"{SNAPSHOT}:{path}"], cwd=ROOT)
    rows = json.loads(contents)
    by_id = {row["id"]: row for row in rows}
    if len(by_id) != len(rows):
        raise ValueError(f"Duplicate IDs in {path}")
    return path, digest(contents), by_id


def operations(source):
    return [match[1] for match in SOURCE_TOKENS.finditer(source) if match[1] is not None]


def family(source, ops):
    # Group examples sharing the same operation set and program structure.
    # Loops and helper use can make the same vocabulary a different exercise.
    shape = "straight-line"
    if len(re.findall(r"(?m)^\s*fn\s+", source)) > 1:
        shape = "helper"
    elif re.search(r"\b(?:for\s+\w+\s+in|while\s+)", source):
        shape = "loop"
    elif re.search(r"\bif\s+", source):
        shape = "choice"
    return f"{'+'.join(sorted(set(ops)))}:{shape}"


def writing_fields(file, row):
    helper = row.get("helper")
    helper_signature = None
    if helper:
        match = re.search(rf"(?m)^\s*(fn\s+{re.escape(helper)}\s*\([^)]*\)[^{{]*)\{{", row["source"])
        if match is None:
            raise ValueError(f"Missing reference helper signature in {row['id']}")
        helper_signature = match[1].strip()
    names = row.get("names")
    if names is None and (file in EXPLICIT_MAIN_NAMES or (file, row["id"]) == ("mixed-writing.json", "surnames")):
        # These existing instructions name their inputs explicitly in prose.
        main = re.search(r"\bfn\s+main\s*\(([^)]*)\)", row["source"])
        if main is None:
            raise ValueError(f"Missing reference main signature in {row['id']}")
        names = re.findall(r"\b([a-zA-Z_][a-zA-Z_0-9]*)\s*:", main[1])
        if len(names) != len(row["params"]):
            raise ValueError(f"Unable to extract all input names in {row['id']}")
    return {
        "task": row["task"],
        "params": row["params"],
        "param_names": names,
        "cases": row["cases"],
        "required_helpers": [helper] if helper else [],
        "required_helper_signature": helper_signature,
        "requires_loop": bool(row.get("loop", False)),
    }


def prepare():
    result = {"snapshot": SNAPSHOT, "reading": [], "writing": [], "repair": []}
    training_rows = [row for file in TRAINING for row in load_suite(file)[2].values()]
    used = {row["source"].strip() for row in training_rows}
    used_prompts = {row["task"].strip() for row in training_rows}
    ids = set()
    for skill, selection in (("reading", READING), ("writing", WRITING), ("repair", REPAIR)):
        for file, targets in selection.items():
            path, file_hash, suite = load_suite(file)
            for task_id in targets:
                row = suite[task_id]
                source = row["source"]
                case_id = f"{file.removesuffix('.json').replace('/', '--')}--{task_id}"
                ops = operations(source)
                if case_id in ids or source.strip() in used:
                    raise ValueError(f"Repeated exercise or training source: {case_id}")
                prompt = row.get("task")
                if prompt is not None and prompt.strip() in used_prompts:
                    raise ValueError(f"Repeated exercise or training prompt: {case_id}")
                if not ops or set(ops) - TEXT_OPERATIONS:
                    raise ValueError(f"Unsupported text calls in {case_id}: {ops}")
                if re.search(r"(?m)^\s*test\b", source):
                    raise ValueError(f"Reference has inline tests: {case_id}")
                ids.add(case_id)
                used.add(source.strip())
                if prompt is not None:
                    used_prompts.add(prompt.strip())
                case = {
                    "id": case_id,
                    "family": family(source, ops),
                    "operations": list(dict.fromkeys(ops)),
                    "origin": {
                        "path": path,
                        "id": task_id,
                        "file_sha256": file_hash,
                        "row_sha256": digest(json_bytes(row)),
                        "source_sha256": digest(source.encode()),
                    },
                }
                if skill == "reading":
                    case.update(source=source, args=row["args"], out=row["expected"])
                else:
                    case.update(writing_fields(file, row))
                    if skill == "writing":
                        case["reference"] = source
                    else:
                        operation = targets[task_id]
                        exact_token = re.compile(rf"\b{re.escape(operation)}\s*\(")
                        if ops.count(operation) != 1 or len(exact_token.findall(source)) != 1:
                            raise ValueError(f"Ambiguous repair location in {case_id}: {operation}")
                        if REPAIR_NAME in source:
                            raise ValueError(f"Repair placeholder already appears in {case_id}")
                        case.update(source=source, mutation={
                            "op": operation, "call_index": 0, "replacement": REPAIR_NAME,
                        })
                result[skill].append(case)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Check the committed manifest")
    args = parser.parse_args()
    manifest = prepare()
    output = HERE / "cases.json"
    contents = json_bytes(manifest)
    if args.check:
        if output.read_bytes() != contents:
            raise SystemExit("Existing exercises do not match the frozen cases.json")
    else:
        output.write_bytes(contents)
    for skill in ("reading", "writing", "repair"):
        rows = manifest[skill]
        families = Counter(row["family"] for row in rows)
        print(f"{skill}: {len(rows)} exercises, {len(families)} families")


if __name__ == "__main__":
    main()
