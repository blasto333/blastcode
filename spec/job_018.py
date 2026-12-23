"""Check the tour seat ranges offline with python3 -I spec/job_018.py."""

import json
import subprocess
import sys
from itertools import product
from pathlib import Path


HERE = Path(__file__).resolve().parent


def measure(header, cases):
    plan = {**header, "cases": cases}
    return subprocess.run(
        [sys.executable, "-I", "-B", HERE / "measure.py"],
        input=json.dumps(plan).encode(), capture_output=True, timeout=5,
    )


def main():
    draft = json.loads((HERE / "tour-riders.blastospec").read_text(encoding="utf-8"))
    header = {key: draft[key] for key in ("version", "operation", "revision", "inputs", "output")}

    def values(name):
        bounds = header["inputs"][name]
        return range(bounds["min"], bounds["max"] + 1)

    valid, excess = [], []
    for guests, assigned, riding in product(values("guests"), values("assigned"), values("riding")):
        inputs = {"guests": guests, "assigned": assigned, "riding": riding}
        case = {"id": f"g{guests}-a{assigned}-r{riding}", "inputs": inputs}
        if riding > assigned:
            excess.append(case)
        else:
            valid.append(case)

    if (len(valid), len(excess)) != (30, 15):
        sys.exit("Check the declared tour ranges before running this example.")

    run = measure(header, valid)
    run.check_returncode()
    report = json.loads(run.stdout)
    rows = report.pop("results")
    if report != {**header, "target": "python"} or len(rows) != len(valid):
        sys.exit("Unexpected Python report header or result count.")
    by_id = {row["id"]: row for row in rows}
    for case in valid:
        inputs = case["inputs"]
        seats = inputs["guests"] + inputs["riding"]
        row = by_id.get(case["id"])
        if row != {**case, "actual": seats} or type(row["actual"]) is not int:
            sys.exit(f"Expected {seats} seats for {inputs}, received {row!r}.")

    # A late error must also suppress every earlier result.
    for case in excess:
        for prefix in ([], valid):
            run = measure(header, [*prefix, case])
            if run.returncode != 1 or run.stdout or b"More guides are riding than assigned" not in run.stderr:
                sys.exit(f"Expected rejection with empty stdout for {case['id']} after {len(prefix)} cases.")

    print(f"{len(valid)} seat counts matched. {len(excess)} excess counts rejected alone and after valid cases.")


if __name__ == "__main__":
    main()
