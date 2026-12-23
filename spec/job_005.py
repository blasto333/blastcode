"""From the repository root run python3 spec/job_005.py [path/to/blasto]."""

import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


def run(command, status=0, plan=None):
    result = subprocess.run(command, capture_output=True, text=True, timeout=5,
                            input=json.dumps(plan) if plan is not None else None)
    if result.returncode != status:
        raise RuntimeError((command, result.returncode, result.stderr, result.stdout))
    return json.loads(result.stdout)


def check(checkers, reports, order, swapped):
    args = []
    checks = []
    for revision in order:
        draft, ids = drafts[revision]
        invalid = revision == swapped
        report = reports[3 - revision] if invalid else reports[revision]
        if args:
            args.append("--also")
        args.extend([draft, "--results", report, "--target", "python"])
        item = dict(file="valid", operation="room.seats.v1", revision=revision,
                    target="python", report="invalid" if invalid else "examples-match",
                    passed=[] if invalid else ids, failed=[], skipped=ids if invalid else [])
        if invalid:
            item["message"] = "Check this report separately with --results and --target."
        checks.append(item)

    state = "invalid" if swapped else "examples-match"
    expected = dict(version=1, state=state, checks=checks)
    for checker in checkers:
        reply = run(checker + args, 1 if swapped else 0)
        if reply != expected:
            raise AssertionError((checker, expected, reply))
    print(", ".join(f"r{item['revision']} {item['report']}" for item in checks))


drafts = {
    1: ("spec/room.blastospec", ["start", "two"]),
    2: ("spec/room-candidate.json", ["start", "two", "one"]),
}


def main():
    reference = ["node"]
    if subprocess.check_output(["node", "-v"]).startswith(b"v20."):
        reference.append("--harmony-json-parse-with-source")
    reference.append("spec/check.mjs")
    checkers = [reference]
    if len(sys.argv) > 1:
        checkers.append([sys.argv[1], "spec", "check"])

    Path(".scratch").mkdir(exist_ok=True)
    with TemporaryDirectory(dir=".scratch") as folder:
        reports = {}
        for revision, (draft, _) in drafts.items():
            plan = run(reference + [draft, "--plan"])
            measured = run([sys.executable, "-I", "-B", "spec/measure.py"], plan=plan)
            reports[revision] = Path(folder) / f"revision-{revision}.json"
            reports[revision].write_text(json.dumps(measured), encoding="utf-8")

        # Substitute one report path at a time and restore the pair after each swap.
        for swapped in (None, 1, None, 2, None):
            for order in ((1, 2), (2, 1)):
                check(checkers, reports, order, swapped)


if __name__ == "__main__":
    main()
