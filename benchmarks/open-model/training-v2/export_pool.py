"""Export training programs to a new JSONL file without running code or calling a model."""
import argparse
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import diversity


def check_links(path):
    for part in (*reversed(path.parents), path):
        if part.is_symlink() or (hasattr(part, "is_junction") and part.is_junction()):
            raise ValueError(f"Unexpected link: {part}")


def inputs(root):
    for name in diversity.PILOTS:
        yield "pilot", root / name
    for name in diversity.EXTRA:
        yield "extra_v2", root / name
    yield "mixed", root / "training-v2/mixed/programs.json"
    for name in ("short", "group_a", "group_b", "large_a", "large_b"):
        yield "projects", root / f"training-v2/projects/{name}.json"
    yield "composed", root / "training-v2/composed.json"
    generated = root / "training-v2/generated"
    check_links(generated)
    if generated.exists():
        for path in sorted(generated.iterdir()):
            if path.name.endswith(".json"):
                yield "generated", path


def unique(pairs):
    obj = dict(pairs)
    if len(obj) != len(pairs):
        raise ValueError("Duplicate JSON field")
    return obj


def normalize(row, where):
    if (not isinstance(row, dict) or row.keys() - {"kind"} != {"id", "source", "task", "cases"}
            or not all(isinstance(row[k], str) for k in ("id", "source", "task"))
            or not row["id"].strip() or not row["source"].strip()):
        raise ValueError(f"{where}: expected a training row")
    kind = "write" if row["task"].strip() else "read"
    if row.get("kind", kind) != kind:
        raise ValueError(f"{where}: kind disagrees with task")
    if not isinstance(row["cases"], list) or not row["cases"]:
        raise ValueError(f"{where}: missing cases")
    seen = set()
    for case in row["cases"]:
        if (not isinstance(case, list) or len(case) != 2 or not isinstance(case[0], list)
                or not all(isinstance(arg, str) for arg in case[0]) or not isinstance(case[1], str)
                or tuple(case[0]) in seen):
            raise ValueError(f"{where}: expected distinct [argument strings, output string] cases")
        seen.add(tuple(case[0]))
    diversity.shape(row["source"])  # Catch empty/comment-only sources and unterminated quotes.
    return dict(row, kind=kind)


def records(root=diversity.ROOT):
    """Yield only allowlisted training rows, preserving source, inputs and answers verbatim."""
    ids, sources = set(), set()
    for origin, path in inputs(root):
        check_links(path)
        name = path.relative_to(root).as_posix()
        if not path.is_file():
            raise ValueError(f"{name}: expected a regular training file")
        batch = json.loads(path.read_bytes(), object_pairs_hook=unique)
        if not isinstance(batch, list) or not batch:
            raise ValueError(f"{name}: expected a nonempty training array")
        for n, item in enumerate(batch, 1):
            where = f"{name} row {n}"
            row = normalize(item, where)
            for field, seen in (("id", ids), ("source", sources)):
                key = row[field].strip()
                if key in seen:
                    raise ValueError(f"{where}: duplicate {field}")
                seen.add(key)
            yield {"file": name, "origin": origin, "row": row}


def export(out, root=diversity.ROOT):
    check_links(out)
    # Validate the whole pool before creating the destination.
    lines = [(json.dumps(record, ensure_ascii=False, separators=(",", ":")) + "\n").encode()
             for record in records(root)]
    with out.open("xb") as stream:
        stream.writelines(lines)
    return len(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", required=True, type=Path, help="New JSONL file")
    args = parser.parse_args()
    try:
        count = export(args.out)
    except (OSError, ValueError, RecursionError) as error:
        parser.error(str(error))
    print(f"Exported {count} training programs to {args.out}")


if __name__ == "__main__":
    main()
