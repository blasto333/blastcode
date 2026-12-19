"""Use the pinned Blasto replay worker offline after reviewing every input."""
import argparse
import json
import os
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import prepare
import trial
from correct import apply_edits

# Use an isolated checkout of the reviewed benchmark worker from PR 116.
# This keeps the two experiments independent of changes to main.
PINS = {
    "benchmarks/open-model/compact/worker.py": "a05dd6ec33ee5d6a21a7f08c1ccf09121164fb4a0e086b3cc8d60203a7fe651b",
    "benchmarks/open-model/compact/replay.py": "849183cebb2e739a8e643b2cd9815bb1deb52d71e3e4d7e6ebd64ba37ba8cd3c",
    "benchmarks/open-model/compact/infer.py": "7dae1e249da981b8e738780948e469b3b9f6c1a3d49222f3ed07907b62b990e4",
    "tests/wasi.mjs": "3961b7b65541bb3cdcf7cc6e3795c87382a5400624cb5853d52f97ae7f5e54d4",
}


def worker(root):
    for name, digest in PINS.items():
        if trial.digest((root / name).read_bytes()) != digest:
            raise ValueError("use the pinned replay checkout")
    sys.path.insert(0, str(root / "benchmarks/open-model/compact"))
    import replay
    return replay


def controls(replay, sandbox):
    tasks = {}
    for skill in trial.LIMITS:
        for task in trial.tasks(skill):
            if skill == "read":
                task["cases"] = [[task["args"], task["expected"]]]
            tasks[task["id"]] = task
    typed = json.loads((HERE / "typed.json").read_bytes())
    lowered = dict(zip(typed, prepare.lower(list(typed.values())), strict=True))
    for arm, keys in (("original", tasks), ("typed", lowered)):
        for key in keys:
            task = tasks[key]
            code = task["source"] if arm == "original" else lowered[key]
            result, _ = replay.run(sandbox, task, code, "verify")
            if (result["passed"] != len(task["cases"]) or result["disagreement"]
                    or not all(result[k] for k in ("names", "params", "tests"))):
                raise ValueError(f"reference failed: {key}")
            print(json.dumps(dict(arm=arm, id=key, code=code, result=result)), flush=True)


def score(replay, sandbox, copies, suggestions, approved):
    tasks = {row["id"]: row for row in trial.tasks("write")}
    runs, queued = {}, []
    for row in copies:
        key = prepare.key(row)
        if key in runs:
            raise ValueError("duplicate program")
        typed = row["arm"] == "typed"
        if suggestions and typed:
            continue
        mode = "verify" if typed else "suggest" if suggestions else "first"
        if row["error"]:
            first, edits = replay.rejected(row["error"]), None
        else:
            first, edits = replay.run(sandbox, tasks[row["id"]], row["code"], mode)
        runs[key] = dict(**prepare.identity(row), sha256=row["sha256"], first=first, after=None)
        if edits:
            queued.append(dict(**prepare.identity(row), code=apply_edits(row["code"], edits)))
    if suggestions:
        return queued
    if (queued or approved) and trial.digest(prepare.encode(queued)) != approved:
        raise ValueError("inspect compiler suggestions and supply the exact --edits hash")
    for row in queued:
        after, _ = replay.run(sandbox, tasks[row["id"]], row["code"], "verify")
        runs[prepare.key(row)]["after"] = dict(**after, code=row["code"])
    return list(runs.values())


def approved_copies(raw, digest, reviewed):
    if trial.digest(raw) != digest:
        raise ValueError("answers have changed")
    copies = prepare.prepare(prepare.decode(raw))
    if trial.digest(prepare.encode(copies)) != reviewed:
        raise ValueError("prepared source has changed")
    return copies


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--worker", type=Path, required=True, help="Pinned worker checkout root")
    parser.add_argument("--blasto", type=Path, required=True)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--references", action="store_true")
    mode.add_argument("--records", type=Path)
    parser.add_argument("--answers", help="Reviewed answer file SHA-256")
    parser.add_argument("--prepared", help="Reviewed prepared source SHA-256")
    changes = parser.add_mutually_exclusive_group()
    changes.add_argument("--suggestions", action="store_true")
    changes.add_argument("--edits", help="Reviewed compiler suggestions SHA-256")
    args = parser.parse_args()
    if "CI" in os.environ or "GITHUB_ACTIONS" in os.environ:
        parser.error("local replay only")
    trial.verify()
    replay = worker(args.worker.resolve(strict=True))
    sandbox = replay.sandbox(args.blasto)
    if args.references:
        if any((args.answers, args.prepared, args.suggestions, args.edits)):
            parser.error("do not combine reference and model runs")
        controls(replay, sandbox)
    else:
        copies = approved_copies(args.records.read_bytes(), args.answers, args.prepared)
        runs = score(replay, sandbox, copies, args.suggestions, args.edits)
        sys.stdout.buffer.write(prepare.encode(runs))


if __name__ == "__main__":
    main()
