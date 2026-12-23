"""Pack trial evidence or restore it to a new directory. Never execute replies."""
import argparse
import json
from pathlib import Path
import re

from archive_prompts import archived_bytes
from correct import apply_edits
from generate import suite_path
from score import source

HERE = Path(__file__).resolve().parent
FOCUS = {"read-public": "compose-public", "read-named": "reading", "read-focus": "focus",
         "read-adapter": "focus", "write-public": "compose-public", "write-cards": "cards",
         "write-focus": "focus-write"}
CARDS = {"read-public": "compose-public", "read-guide": "reading", "read-named": "reading",
         "read-adapter": "reading", "write-public": "compose-public", "write-short": "short-v3",
         "write-cards": "cards", "write-adapter": "cards"}
COMPOSE = {"read-public": "compose-public", "read-named": "reading", "read-adapter": "reading",
           "write-public": "compose-public", "write-short": "short-v3",
           "write-text": "text-v2", "write-adapter": "text-v2"}
INPUTS = ("smol-base", "smol-header", "qwen-base", "qwen-header")
SPACING = ("separate", "literal", "separate-adapter", "literal-adapter")
MIXED = {"read-baseline": "labels-public", "read-named": "reading", "read-adapter": "reading",
         "write-baseline": "labels-public", "write-short": "short-v3", "write-adapter": "short-v3"}
MIXED_PLAIN = {run: guide for run, guide in MIXED.items() if not run.endswith("-adapter")}
GUIDES = {"read-baseline": "labels-public", "read-named": "reading", "read-adapter": "reading",
          "write-baseline": "labels-public", "write-guide": "text-v2",
          "write-quoted": "text-v2", "write-adapter": "text-v2"}


def encode(value):
    return (json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")) + "\n").encode()


def runs(spacing=False, mixed=False, mixed_plain=False, inputs=False, compose=False, cards=False,
         focus=False, fresh_v2=False):
    mixed = mixed or mixed_plain
    study = "mixed" if mixed else "spacing" if spacing else "labels"
    if focus or fresh_v2:
        study, guides = ("fresh-v2" if fresh_v2 else "focus"), FOCUS
    elif cards:
        study, guides = "cards", CARDS
    elif compose:
        study, guides = "compose", COMPOSE
    elif inputs:
        study, guides = "header", dict.fromkeys(INPUTS, "short-v3")
    elif mixed:
        guides = MIXED_PLAIN if mixed_plain else MIXED
    else:
        guides = dict.fromkeys(SPACING, "text-v2") if spacing else GUIDES
    for run, context in guides.items():
        suite = suite_path(study, run.startswith("read-"))
        ids = [task["id"] for task in json.loads(suite.read_bytes())]
        if not all(re.fullmatch("[a-z0-9_-]+", key) for key in ids):
            raise ValueError("Invalid fixture ID")
        guide = archived_bytes(HERE / "contexts" / (context + ".txt"))
        versions = ["after", "preview"] if spacing else []
        if (mixed or cards or focus or fresh_v2) and run.startswith("write-"):
            versions = ["after"]
        elif run in ("write-baseline", "write-guide", "write-quoted"):
            versions = ["before", "after"]
        yield run, ids, guide, versions


def read(path):
    if path.is_symlink() or path.parent.is_symlink():
        raise ValueError(f"Unexpected link {path}")
    data = json.loads(path.read_bytes())
    if isinstance(data, dict):
        data.pop("seconds", None)
    return data


def corrected(first, edits):
    if edits:
        return dict(first, text=apply_edits(source(first["text"]), edits), compiler_edits=edits)
    return first


def reading(rows):
    return {"rows": rows, "correct": sum(r["success"] for r in rows), "total": len(rows)}


def pack(root, **options):
    for run, ids, guide, versions in runs(**options):
        reports = {}
        for name in [run] + [run + "-" + v for v in versions]:
            path = root / name / "llms.txt"
            if path.parent.is_symlink() or path.is_symlink() or path.read_bytes() != guide:
                raise ValueError(f"Guide mismatch in {name}")
            data = read(root / (name + ".json"))
            rows = data["rows"] if name.startswith("read-") else data
            if [row["id"] for row in rows] != ids or (name.startswith("read-") and data != reading(rows)):
                raise ValueError(f"Unexpected score IDs in {name}")
            reports[name] = rows
        for i, key in enumerate(ids):
            first = read(root / run / (key + ".json"))
            score = reports[run][i]
            if first["id"] != key:
                raise ValueError(f"Wrong reply for {run}/{key}")
            record = {"run": run, "reply": first, "score": score}
            for v in versions:
                name = run + "-" + v
                copy, row = read(root / name / (key + ".json")), reports[name][i]
                edits = copy.get("compiler_edits", [])
                if corrected(first, edits) != copy:
                    raise ValueError(f"Unexplained change in {name}/{key}")
                if not edits and row != score:
                    raise ValueError(f"Scores changed without an edit in {name}/{key}")
                if edits:
                    delta = {k: val for k, val in row.items() if k not in score or score[k] != val}
                    record[v] = {"edits": edits, "set": delta, "drop": sorted(score.keys() - row.keys())}
            yield encode(record)


def unpack(stream, root, **options):
    root.mkdir()
    for run, ids, guide, versions in runs(**options):
        records = [json.loads(stream.readline()) for _ in ids]
        for v in [""] + versions:
            folder = root / (run + "-" + v if v else run)
            folder.mkdir()
            (folder / "llms.txt").write_bytes(guide)
            rows = []
            for key, record in zip(ids, records, strict=True):
                first, score = record["reply"], record["score"]
                if record["run"] != run or first["id"] != key or score["id"] != key:
                    raise ValueError(f"Wrong record for {run}/{key}")
                diff = record.get(v, {}) if v else {}
                (folder / (key + ".json")).write_bytes(encode(corrected(first, diff.get("edits", []))))
                row = {k: val for k, val in score.items() if k not in diff.get("drop", [])}
                row.update(diff.get("set", {}))
                rows.append(row)
            data = reading(rows) if run.startswith("read-") else rows
            folder.with_suffix(".json").write_bytes(encode(data))
    if stream.readline():
        raise ValueError("Extra evidence records")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["pack", "unpack"])
    parser.add_argument("src", type=Path)
    parser.add_argument("dest", type=Path)
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--fresh-v2", action="store_true", help="Use the independent follow-up study")
    group.add_argument("--focus", action="store_true", help="Use the focused guides study")
    group.add_argument("--cards", action="store_true", help="Use the short examples study")
    group.add_argument("--compose", action="store_true", help="Use the two-input text and reading study")
    group.add_argument("--inputs", action="store_true", help="Use the multi-input study")
    group.add_argument("--mixed", action="store_true", help="Use the mixed study")
    group.add_argument("--mixed-plain", action="store_true", help="Use the mixed study without an adapter")
    group.add_argument("--spacing", action="store_true", help="Use the spacing study")
    args = parser.parse_args()
    options = dict(spacing=args.spacing, mixed=args.mixed, mixed_plain=args.mixed_plain,
                   inputs=args.inputs, compose=args.compose, cards=args.cards, focus=args.focus,
                   fresh_v2=args.fresh_v2)
    if args.action == "pack":
        data = b"".join(pack(args.src, **options))
        with args.dest.open("xb") as stream:
            stream.write(data)
    else:
        with args.src.open("rb") as stream:
            unpack(stream, args.dest, **options)
