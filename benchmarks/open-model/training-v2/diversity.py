"""Compare training sources offline. Never compile, execute or train on them."""
import argparse
from collections import defaultdict
import json
from pathlib import Path
import re
from typing import NamedTuple


ROOT = Path(__file__).resolve().parents[1]
# Explicit paths keep evaluation files out of the inventory.
PILOTS = ("train.json", "read-train.json", "text-train.json", "focus-train.json")
EXTRA = ("training-v2/helpers/decisions.json", "training-v2/helpers/namespaces.json",
         "training-v2/helpers/pure.json", "training-v2/helpers/text.json",
         "training-v2/loops/read-train.json")
FIXED = set("""
function main const let console log fail if else for of while break continue return test interface length
string boolean i8 i16 i32 i64 u8 u16 u32 u64 checked_i8 checked_i16 checked_i32
checked_i64 checked_u8 checked_u16 checked_u32 checked_u64
""".split())
TOKEN = re.compile(
    r"'(?:[^'\\\r\n]|\\.)*'|"
    r'//[^\n]*|`(?:[^`\\]|\\.)*`|"(?:[^"\\\r\n]|\\.)*"|\.[a-zA-Z_]+(?=\s*\()'
    r'|@stdin|@GET|[A-Za-z_][A-Za-z_0-9]*|[0-9]+|=>|<=|>=|===|!==|\?\?|\+\+|--|[+*/%-]=|&&|\|\||\S',
    re.DOTALL)


def shape(source):
    """Approximate structure by token order and identifier reuse, without resolving scope."""
    tokens, names = [], {}
    for match in TOKEN.finditer(source):
        token = match[0]
        if token.startswith("//"):
            continue
        if token in ('"', "'", '`'):
            raise ValueError("unterminated string")
        if token.startswith(('"', "'", '`')):
            token = "<string>"
        elif token.isdecimal():
            token = "<number>"
        elif token in ("true", "false"):
            token = "<boolean>"
        elif token.isidentifier() and token not in FIXED:
            token = names.setdefault(token, len(names))
        tokens.append(token)
    if not tokens:
        raise ValueError("empty source")
    return tuple(tokens)


class Program(NamedTuple):
    ref: str
    source: str
    shape: tuple
    cases: int
    pairs: int


def load(path, label):
    def unique_fields(pairs):
        fields = dict(pairs)
        if len(fields) != len(pairs):
            raise ValueError(f"{label}: duplicate JSON field")
        return fields

    rows = json.loads(path.read_bytes(), object_pairs_hook=unique_fields)
    if not isinstance(rows, list) or not rows:
        raise ValueError(f"{label}: expected a nonempty array")
    programs, ids = [], set()
    for n, row in enumerate(rows, 1):
        if not isinstance(row, dict) or not all(isinstance(row.get(k), str) for k in ("id", "source", "task")):
            raise ValueError(f"{label} row {n}: expected id, source and task strings")
        key, cases = row["id"].strip(), row.get("cases")
        if not key or key in ids:
            raise ValueError(f"{label} row {n}: missing or repeated id")
        ids.add(key)
        ref = f"{label}:{key}"
        kind = "write" if row["task"].strip() else "read"
        if row.get("kind", kind) != kind:
            raise ValueError(f"{ref}: reading tasks must be empty and writing tasks nonempty")
        if not isinstance(cases, list) or not cases:
            raise ValueError(f"{ref}: expected at least one case")
        inputs = set()
        for case in cases:
            if (not isinstance(case, list) or len(case) != 2 or not isinstance(case[0], list)
                    or not all(isinstance(s, str) for s in case[0]) or not isinstance(case[1], str)
                    or tuple(case[0]) in inputs):
                raise ValueError(f"{ref}: expected distinct [argument strings, output string] cases")
            inputs.add(tuple(case[0]))
        source = row["source"].strip()
        # Writing cases verify a single answer. Only the focus pilot uses multiple
        # reading inputs per source. Count all available inputs for future sets.
        pairs = 1 if kind == "write" or label in ("train.json", "read-train.json") else len(cases)
        programs.append(Program(ref, source, shape(source), len(cases), pairs))
    return programs


def counts(rows):
    return dict(programs=len(rows), cases=sum(r.cases for r in rows), pairs=sum(r.pairs for r in rows),
                distinct_sources=len({r.source for r in rows}), shapes=len({r.shape for r in rows}))


def repeats(rows, field, candidates_only=False):
    groups = defaultdict(list)
    for row in rows:
        groups[getattr(row, field)].append(row.ref)
    return sorted(sorted(g) for g in groups.values() if len(g) > 1
                  and (not candidates_only or any(ref.startswith("candidates:") for ref in g)))


def audit(candidates=None):
    data = {key: load(ROOT / key, key) for key in PILOTS + EXTRA}
    pilots = [r for k in PILOTS for r in data[k]]
    extra = [r for k in EXTRA for r in data[k]]
    baseline = pilots + extra
    result = {
        "scope": "Separate pilots. Extra and candidate pairs are potential training examples only.",
        "method": ("Ignore comments and spacing, rename identifiers by first use and mask literal values. "
                   "Matching shapes can differ in behavior and distinct shapes can share logic."),
        "datasets": {key: counts(rows) for key, rows in data.items()},
        "pilots": counts(pilots), "extra_v2": counts(extra), "baseline": counts(baseline),
        "exact_duplicates": repeats(baseline, "source"),
    }
    result["extra_v2"]["new_shapes"] = result["baseline"]["shapes"] - result["pilots"]["shapes"]
    if candidates is not None:
        rows = load(candidates, "candidates")
        result["candidates"] = {
            **counts(rows),
            "new_shapes": len({r.shape for r in rows} - {r.shape for r in baseline}),
            "exact_duplicates": repeats(baseline + rows, "source", True),
            "shape_overlaps": repeats(baseline + rows, "shape", True),
        }
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--candidates", type=Path, help="Extra training-only JSON array to screen")
    args = parser.parse_args()
    try:
        report = audit(args.candidates)
    except (OSError, ValueError) as error:
        parser.error(str(error))
    print(json.dumps(report, indent=2))
    if report["exact_duplicates"] or report.get("candidates", {}).get("shape_overlaps"):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
