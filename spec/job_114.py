"""Run python3 -I spec/job_114.py to demonstrate a Spec mismatch (exit 4).

Add --native to compare the reference with .scratch/target/debug/blasto.
Whole-degree rounding here simulates loss of precision in one saved report.
"""

import json
import subprocess
import sys
from fractions import Fraction
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[1]
SCRATCH = ROOT / ".scratch"
CELSIUS = {"min": 0, "max": 100, "unit": "celsius"}
FAHRENHEIT = {"min": 32, "max": 212, "unit": "fahrenheit"}
POINTS = [("freezing", 0, 32), ("room", 20, 68), ("boiling", 100, 212)]


def to_fahrenheit(celsius):
    return 32 + Fraction(9, 5) * celsius


def to_celsius(fahrenheit):
    return (fahrenheit - 32) * Fraction(5, 9)


def draft(name, source, destination, examples):
    return {
        "version": 2, "operation": f"temperature.{name}.v1", "revision": 1,
        "purpose": f"Convert temperatures along the {name} path.",
        "inputs": {"degrees": source}, "output": destination,
        "examples": [
            {"id": key, "inputs": {"degrees": start}, "expected": end,
             "rule": f"{start} degrees {source['unit']} should give {end} degrees {destination['unit']}."}
            for key, start, end in examples
        ],
    }


def measure(plan, convert):
    interface = plan.copy()
    results = []
    for case in interface.pop("cases"):
        value = convert(case["inputs"]["degrees"])
        if value != int(value):
            raise ValueError("Unexpected fractional result in a whole-degree example.")
        results.append({**case, "actual": int(value)})
    return {**interface, "target": "python", "results": results}


def exercise(work, native):
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")  # Number validation in spec/data.mjs
    commands = [[*node, ROOT / "spec/check.mjs"]]
    if native:
        cli = SCRATCH / "target/debug/blasto"
        if not cli.is_file():
            sys.exit("--native requires a local build at .scratch/target/debug/blasto.")
        commands.append([cli, "spec", "check"])

    def check(code, *args):
        replies = []
        for command in commands:
            run = subprocess.run([*command, *args, "--json"], capture_output=True, timeout=5)
            if run.returncode != code or run.stderr:
                raise RuntimeError(f"{command[0]} exited {run.returncode}, expected {code}. "
                                   f"{run.stdout!r} {run.stderr!r}")
            replies.append(json.loads(run.stdout))
        if replies[0] != replies[-1]:
            raise AssertionError("Native and reference replies differ.")
        return replies[0]

    def save(name, data):
        path = work / name
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    reports = {}

    def add(name, source, destination, examples, convert):
        path = save(name + ".json", draft(name, source, destination, examples))
        plan = check(0, path, "--plan")
        reports[path] = save(name + "-results.json", measure(plan, convert))
        return path, plan

    def group(code):
        args = []
        for path, report in reports.items():
            if args:
                args.append("--also")
            args.extend([path, "--results", report, "--target", "python"])
        return check(code, *args)

    # Known pairs catch incorrect formulas even if they happen to cancel on return.
    add("c-to-f", CELSIUS, FAHRENHEIT, POINTS, to_fahrenheit)
    add("f-to-c", FAHRENHEIT, CELSIUS, [(key, f, c) for key, c, f in POINTS], to_celsius)
    add("c-to-f-to-c", CELSIUS, CELSIUS, [(key, c, c) for key, c, _ in POINTS],
        lambda c: to_celsius(to_fahrenheit(c)))
    trips = [(key, f, f) for key, _, f in POINTS] + [("rounding", 33, 33)]
    path, plan = add("f-to-c-to-f", FAHRENHEIT, FAHRENHEIT, trips,
                     lambda f: to_fahrenheit(to_celsius(f)))

    exact = group(0)
    ids = [key for key, _, _ in POINTS]
    passed = [item["passed"] for item in exact["checks"]]
    if exact["state"] != "examples-match" or passed != [ids, ids, ids, [*ids, "rounding"]]:
        raise AssertionError(exact)

    # Replay the same Fahrenheit round trips using the rounded Celsius display as input.
    rounded = measure(plan, lambda f: round(to_fahrenheit(round(to_celsius(f)))))
    reports[path] = save("rounded.json", rounded)
    mismatch = group(4)
    before, after = exact["checks"], mismatch["checks"]
    failure = {**before[-1], "report": "mismatch", "passed": ids, "failed": ["rounding"]}
    if mismatch["state"] != "mismatch" or after != [*before[:-1], failure]:
        raise AssertionError(mismatch)

    # A different starting temperature invalidates the report even with a plausible return.
    loss = next(row for row in rounded["results"] if row["id"] == "rounding")
    start, returned = loss["inputs"]["degrees"], loss["actual"]
    if (start, returned) != (33, 34):
        raise AssertionError(loss)
    loss["inputs"] = {"degrees": 34}
    reports[path] = save("stale.json", rounded)
    invalid = group(1)
    skipped = invalid["checks"][-1]
    if (invalid["state"] != "invalid" or invalid["checks"][:-1] != before[:-1]
            or skipped["report"] != "invalid" or skipped["skipped"] != before[-1]["passed"]
            or skipped["passed"] or skipped["failed"]):
        raise AssertionError(invalid)

    print("Native and reference agreed." if native else "Node reference only.", file=sys.stderr)
    print("All 13 exact examples matched (exit 0). The stale report was invalid (exit 1).", file=sys.stderr)
    print(f"Rounding mismatch (exit 4)  {start}°F → {round(to_celsius(start))}°C → {returned}°F, "
          f"expected {start}°F.", file=sys.stderr)
    print(json.dumps(mismatch))


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--native"]):
        sys.exit("Usage: python3 -I spec/job_114.py [--native]")
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job_114-") as directory:
        exercise(Path(directory), "--native" in sys.argv)
    sys.exit(4)
