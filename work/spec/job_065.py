"""Run with python3 -I spec/job_065.py. Set BLASTO_SPEC_TEST_CLI to also check a local build."""

import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent
SCRATCH = SPEC.parent / ".scratch"


def checkers():
    node = ["node"]
    # The reference reader uses the source token supplied to JSON.parse.
    if subprocess.check_output(["node", "--version"], text=True).startswith("v20."):
        node.append("--harmony-json-parse-with-source")
    yield [*node, SPEC / "check.mjs"]
    if native := os.environ.get("BLASTO_SPEC_TEST_CLI"):
        yield [Path(native).resolve(), "spec", "check"]


def exercise(work):
    commands = list(checkers())

    def check(code, *args, expected=None):
        for command in commands:
            result = subprocess.run([*command, *args], capture_output=True, text=True, timeout=5)
            if result.returncode != code or result.stderr:
                raise AssertionError(f"{result.args} expected exit {code}, got {result}")
            reply = json.loads(result.stdout)
            if expected is None:
                expected = reply  # Compare the native plan with the reference plan.
            elif reply != expected:
                raise AssertionError(f"{result.args} expected {expected!r}, got {reply!r}")
        return expected

    base = SPEC / "cart-flow.blastospec"
    cart = json.loads(base.read_text(encoding="utf-8"))
    samples = next(row for row in cart["examples"] if row["id"] == "samples")
    steps = samples["steps"]

    def variant(name, sample_steps):
        path = work / name
        row = {**samples, "steps": sample_steps}
        rows = [row if old is samples else old for old in cart["examples"]]
        path.write_text(json.dumps({**cart, "examples": rows}), encoding="utf-8")
        return path

    same = variant("same.json", steps)
    short = variant("short.json", steps[:-1])
    # Returning to the same quantity and total must still expose both calls.
    add = {"action": "add", "inputs": {"count": 1}, "state": {"price": 0, "quantity": 1}, "expected": 0}
    clear = {"action": "clear", "inputs": {}, "state": {"price": 0, "quantity": 0}, "expected": 0}
    long = variant("long.json", [*steps, add, clear])
    check(0, same, "--against", base, expected={"state": "valid", "examples": 2})

    # A saved Python report must match on its own before testing review precedence.
    reports = {}
    for file in (short, base, long):
        plan = check(0, file, "--plan")
        if file == base:
            check(0, same, "--against", base, "--plan", expected=plan)
        report = work / (file.stem + "-results.json")
        raw = subprocess.check_output([sys.executable, "-I", SPEC / "measure.py"],
                                      input=json.dumps(plan).encode(), timeout=5)
        report.write_bytes(raw)
        result = next(row for row in json.loads(raw)["results"] if row["id"] == "samples")
        if result["steps"][-1]["actual"] != 0:
            raise AssertionError(f"{file.name} must end at zero")
        reports[file] = ["--results", report, "--target", "python"]
        check(0, file, *reports[file], expected={"state": "examples-match", "target": "python", "examples": 2})

    def review(candidate, baseline, *changes):
        args = [candidate, "--against", baseline]
        expected = {"state": "review-needed", "changes": list(changes)}
        check(3, *args, expected=expected)
        check(3, *args, *reports[candidate], expected=expected)
        check(3, *args, "--plan", expected={"state": "review-needed"})
        check(1, candidate, *reports[baseline],
              expected={"state": "invalid", "message": "Different step count for samples."})
        print(f"{candidate.name} against {baseline.name} returned 3 and withheld the plan.")
        print(*changes, sep="\n")

    review(short, base, "Removed samples step 2 remove(count=3) → price=0, quantity=0, output 0.")
    review(base, short, "Added samples step 2 remove(count=3) → price=0, quantity=0, output 0.")
    review(long, base,
           "Added samples step 3 add(count=1) → price=0, quantity=1, output 0.",
           "Added samples step 4 clear() → price=0, quantity=0, output 0.")
    review(base, long,
           "Removed samples step 3 add(count=1) → price=0, quantity=1, output 0.",
           "Removed samples step 4 clear() → price=0, quantity=0, output 0.")

    bad = variant("invalid.json", [*steps, add, {**clear, "action": "unknown"}])
    for candidate, baseline in ((bad, base), (base, bad)):
        for flags in ([], ["--plan"]):
            check(1, candidate, "--against", baseline, *flags,
                  expected={"state": "invalid", "message": "Unknown action."})
    print("Passed with reference and native." if len(commands) == 2 else "Reference passed. Native not run.")


if __name__ == "__main__":
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job_065-") as directory:
        exercise(Path(directory))
