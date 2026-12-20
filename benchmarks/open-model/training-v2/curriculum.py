"""Plan a bounded teacher request from trusted rules. No model access or evaluation inputs."""
import argparse
import json
import os
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from activities import ACTIVITIES
from teacher_steps import TEACHER_STEPS
from amounts import AMOUNTS

COUNTS = (1, 4, 8, 16, 32)
GENERATED = HERE / "generated"
BASE = json.loads((HERE / "lessons.json").read_bytes())


def combine(activity, adjustment):
    name, params, first, compute = activity
    slug, extra, second, apply = adjustment
    fields = (*params, extra)
    key = f"train_{name}_{slug}"
    if len(set(fields)) != len(fields):
        raise ValueError(f"Duplicate parameter for {key}")
    header = f"fn {key}(" + ", ".join(f"{v}: u32" for v in fields) + ") -> u32 !pure {"
    task = f"All inputs are 0 to 20 inclusive. First find a result. {first} Then adjust that result. {second} Return only the adjusted number."
    # Include extremes, unequal pairs, small numbers and a range of divisors.
    inputs = [(0, 0, 0), (20, 20, 20), (1, 0, 2), (0, 5, 3), (3, 2, 0),
              (4, 9, 1), (7, 3, 8), (9, 4, 6), (12, 12, 19), (19, 17, 4),
              (20, 1, 7), (1, 20, 20), (8, 0, 10), (6, 11, 3), (2, 2, 1)]
    cases = []
    for a, b, k in inputs:
        args = [a, b] if len(params) == 2 else [a]
        cases.append([args + [k], apply(compute(*args), k)])
    return dict(id=key, header=header, task=task, cases=cases)


def catalog():
    # Mix operations within a paid call. Keys stay tied to the two named rules.
    activities = AMOUNTS + ACTIVITIES
    lessons = list(BASE)
    for offset in range(len(TEACHER_STEPS)):
        for i, activity in enumerate(activities):
            lessons.append(combine(activity, TEACHER_STEPS[(i + offset) % len(TEACHER_STEPS)]))
    by_id = {item["id"]: item for item in lessons}
    if len(by_id) != len(lessons) or any(not re.fullmatch("train_[a-z0-9_]{1,56}", k) for k in by_id):
        raise ValueError("Invalid or repeated lesson ID")
    return by_id


LESSONS = catalog()


def pending(directory, start=0):
    if directory.is_symlink():
        raise ValueError("Unexpected link in training data")
    keys = list(LESSONS)
    if type(start) is not int or not 0 <= start < len(keys):
        raise ValueError("Invalid lesson offset")
    # An optional starting position lets the owner bypass a hard exercise.
    return [key for key in keys[start:] + keys[:start]
            if not os.path.lexists(directory / (key + ".json"))]


def plan(count, start=0, directory=GENERATED):
    if count not in COUNTS or type(count) is not int:
        raise ValueError("Invalid training batch size")
    keys = pending(directory, start)
    # No test inputs, solutions, codebase files or student answers leave this step.
    rows = [{field: LESSONS[key][field] for field in ("id", "header", "task")}
            for key in keys[:count]]
    return rows, len(keys)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--count", type=int, choices=COUNTS, default=8)
    parser.add_argument("--start", type=int, default=0)
    parser.add_argument("--out", type=Path, help="Create a new file containing prompts only")
    args = parser.parse_args()
    rows, available = plan(args.count, args.start)
    if args.out:
        with args.out.open("x", encoding="utf8") as out:
            json.dump(rows, out, separators=(",", ":"))
    calls = (len(rows) + 7) // 8
    message = (f"{available} of {len(LESSONS)} lessons remain. Selected {len(rows)} programs. "
               f"Maximum {calls} paid requests, up to {calls * 4096} output tokens in total."
               if rows else "All lessons are saved. No model request is needed. Add a new rule to expand the catalog.")
    print(message)
    if args.out and os.environ.get("GITHUB_OUTPUT"):
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="ascii") as out:
            print(f"selected={len(rows)}", file=out)
        if os.environ.get("GITHUB_STEP_SUMMARY"):
            with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf8") as out:
                print(message, file=out)


if __name__ == "__main__":
    main()
