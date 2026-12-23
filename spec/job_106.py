"""Replay synthetic library reports with python3 -I spec/job_106.py.

Add --native .scratch/target/debug/blasto to compare a build from this copy.
The helper exits successfully when the checkers give the expected verdicts.
"""

import argparse
import json
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[1]
SCRATCH = ROOT / ".scratch"
BOOKS = {"unit": "books", "min": 0, "max": 4}
TARGET = "library-desk"


def replay(folder, commands):
    def save(name, data):
        path = folder / (name + ".json")
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    def header(action):
        return dict(version=2, operation=f"library.{action}.v1", revision=1,
                    inputs={"loans": BOOKS}, output=BOOKS)

    def rule(action, purpose, examples):
        return save(action, dict(**header(action), purpose=purpose, examples=[
            dict(id=name, inputs={"loans": count}, expected=answer, rule=text)
            for name, count, answer, text in examples
        ]))

    def measured(draft, results):
        report = save(draft.stem + "-results", dict(**header(draft.stem), target=TARGET, results=[
            dict(id=name, inputs={"loans": count}, actual=value)
            for name, count, value in results
        ]))
        return [draft, "--results", report, "--target", TARGET]

    def check(code, expected, *args):
        for command in commands:
            run = subprocess.run([*command, *args, "--json"], capture_output=True, timeout=5)
            checker = Path(command[0]).name
            if run.returncode != code or run.stderr:
                raise RuntimeError(f"{checker} exited {run.returncode}, expected {code} and no stderr.")
            reply = json.loads(run.stdout)
            if reply != expected:
                raise RuntimeError(f"Unexpected {checker} reply for {expected['state']}.")
        return reply

    # Rules and saved observations are independent. IDs are local to each rule.
    borrowing = rule("borrow", "Count loans after borrowing a book.", [
        ("one", 1, 2, "Borrowing another book brings the count to two."),
        ("two", 2, 3, "Borrowing another book brings the count to three."),
    ])
    returns = rule("return", "Count loans after returning a book.", [
        ("one", 1, 0, "Returning the last book leaves no loans."),
        ("two", 2, 1, "Returning one of two books leaves one on loan."),
    ])
    renewals = rule("renew", "Count loans after renewing a book.", [
        ("one", 1, 1, "Renewing the only book leaves one on loan."),
        ("two", 2, 2, "Renewing one of two books leaves both on loan."),
        ("three", 3, 3, "Renewing one of three books leaves all three on loan."),
    ])
    borrow = measured(borrowing, [("one", 1, 2), ("two", 2, 3)])
    returned = measured(returns, [("one", 1, 0), ("two", 2, 2)])

    def summary(action, report, passed, failed, skipped, **extra):
        return dict(file="valid", operation=f"library.{action}.v1", revision=1, target=TARGET,
                    report=report, passed=passed, failed=failed, skipped=skipped, **extra)

    borrowed = summary("borrow", "examples-match", ["one", "two"], [], [])
    outstanding = summary("return", "mismatch", ["one"], ["two"], [])
    ids = ["one", "two", "three"]
    valid = summary("renew", "examples-match", ids, [], [])
    wrong = summary("renew", "mismatch", ["one", "three"], ["two"], [])
    invalid = summary("renew", "invalid", [], [], ids,
                      message="Check this report separately with --results and --target.")

    def group(rows, renewal, error=None):
        renew = measured(renewals, rows)
        if error:
            check(1, dict(state="invalid", message=error), *renew)
        elif renewal["failed"]:
            check(4, dict(state="mismatch", target=TARGET, failed=["two"]), *renew)
        else:
            check(0, dict(state="examples-match", target=TARGET, examples=3), *renew)
        # The return still fails even when all renewals match.
        code, state = (1, "invalid") if error else (4, "mismatch")
        expected = dict(version=1, state=state, checks=[borrowed, renewal, outstanding])
        return check(code, expected, *borrow, "--also", *renew, "--also", *returned)

    one, two, three = ("one", 1, 1), ("two", 2, 2), ("three", 3, 3)
    conflicting = ("two", 2, 3)
    group([one, two, three], valid)
    group([one, conflicting, three], wrong)
    group([one, two, three, conflicting], invalid, "Provide exactly one result per example.")
    # Keep the row count right to reach the ID check. Neither reading wins.
    repeated = "Unknown or repeated result ID."
    group([one, conflicting, two], invalid, repeated)
    return group([one, two, conflicting], invalid, repeated)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=Path, help="Also run a local Blasto executable.")
    args = parser.parse_args()
    node = ["node"]
    if subprocess.check_output(["node", "--version"]).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    commands = [[*node, ROOT / "spec/check.mjs"]]
    if args.native:
        binary = args.native.resolve()
        if not binary.is_relative_to(ROOT):
            parser.error("Use a build from this checkout.")
        commands.append([binary, "spec", "check"])
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job_106-") as folder:
        print(json.dumps(replay(Path(folder), commands), indent=2))
