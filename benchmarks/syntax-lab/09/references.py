"""Check every frozen pair, all saved cases and each masked region offline."""
import argparse
import json
from pathlib import Path

import isolate
from plan import ARMS, HOLE, INLINE, frozen, load_row, render


def controls(compilers, case):
    row = load_row(case)
    expected = case["expected"]
    if expected != row.get("cases", [[row.get("args"), row.get("expected")]]):
        raise ValueError("Expected output changed")
    for side, arm in enumerate(ARMS):
        source, expr = render(case, arm)
        sources = [source]
        if side == 0 and case["id"] in INLINE:
            sources.append(row["source"])
        for program in sources:
            report = isolate.evaluate(compilers[side], program, [a for a, _ in expected], reviewed=True)
            for target in ("native", "wasi"):
                result = report.get(target, {})
                actual = [(r["code"], r["out"]) for r in result.get("runs", [])]
                if result.get("code") != 0 or actual != [(0, y + "\n") for _, y in expected]:
                    raise AssertionError((case["id"], arm, target, report))
        reject(compilers[1 - side], source)
        if "repair" in case["skills"]:
            reject(compilers[side], source.replace(expr, HOLE), "unresolved expression hole")


def reject(cli, source, reason=""):
    check = isolate.evaluate(cli, source, reviewed=True)["check"]
    if check["code"] != 1 or json.loads(check["out"])["code"] != "parse" or reason not in check["out"]:
        raise AssertionError((source, check))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("compilers", type=Path, nargs=2)
    args = parser.parse_args()
    cases = frozen()[0]["cases"]
    for case in cases:
        controls(args.compilers, case)
        print(case["id"], len(case["expected"]), "passed", flush=True)
    print(len(cases), "pairs,", sum(len(c["expected"]) for c in cases), "inputs per arm per target")
