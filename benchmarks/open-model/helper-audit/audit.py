"""Check whether main can reach a required Blasto helper without running the program."""
import argparse
import json
from pathlib import Path
import subprocess


def audit(blasto, source, helper):
    result = subprocess.run(
        [blasto, "doc", source.absolute(), "--affected", helper, "--json"],
        stdin=subprocess.DEVNULL, capture_output=True, timeout=30,
    )
    try:
        report = json.loads(result.stdout)
    except ValueError as error:
        raise ValueError("blasto doc did not return valid JSON") from error
    if not isinstance(report, dict):
        raise ValueError("expected a JSON object from blasto doc")
    if result.returncode:
        # Only an unknown function in a checked program is a missing helper.
        if (result.returncode == 1 and report.get("ok") is False
                and report.get("code") == "function"):
            return {"helper": helper, "status": "missing"}
        raise ValueError(f"blasto doc failed ({report.get('code', 'unknown error')})")

    if (report.get("ok") is not True or report.get("schema") != "blasto.affected.v1"
            or report.get("function") != helper):
        raise ValueError("expected a blasto.affected.v1 report for the requested helper")

    # Missing evidence is an error. Only an explicit empty list means no matches.
    callers = report.get("callers")
    tests = report.get("tests")
    if not isinstance(callers, list) or not isinstance(tests, list):
        raise ValueError("expected callers and tests from blasto doc")
    names = [c.get("name") if isinstance(c, dict) else None for c in callers]
    numbers = [t.get("number") if isinstance(t, dict) else None for t in tests]
    if not all(isinstance(name, str) and name for name in names):
        raise ValueError("invalid caller name from blasto doc")
    if not all(type(number) is int and number > 0 for number in numbers):
        raise ValueError("invalid test number from blasto doc")

    # The compiler follows calls transitively, including calls from other helpers.
    if "main" in names:
        status = "reachable"
    elif numbers:
        status = "test-only"
    else:
        status = "unused"
    return {"helper": helper, "status": status, "callers": names, "tests": numbers}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", required=True, type=Path, help="path to the source build")
    parser.add_argument("--helper", required=True, help="required helper name, including any namespace")
    parser.add_argument("source", type=Path, help="one reviewed .blasto file")
    args = parser.parse_args()
    if not args.helper.strip() or args.helper == "main":
        parser.error("choose a helper other than main")
    try:
        report = audit(args.blasto.absolute(), args.source, args.helper)
    except (OSError, ValueError, subprocess.TimeoutExpired) as error:
        parser.error(str(error))
    print(json.dumps(report))
    return 0 if report["status"] == "reachable" else 1


if __name__ == "__main__":
    raise SystemExit(main())
