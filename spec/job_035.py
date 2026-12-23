"""Run python3 -I spec/job_035.py. The invalid group should exit 1.

The synthetic shop charges one cent for an empty order and the cart charges
two. Both fail with a valid catalog (exit 4) and stay visible after the last
lookup uses a numeric missing flag (exit 1).
Set BLASTO_SPEC_TEST_CLI to a local Blasto build to compare both checkers.
Exit 2 means the example could not reproduce the expected result.
"""

import json
import os
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent


def run(command, code=0, data=None):
    result = subprocess.run(command, cwd=SPEC, input=data, capture_output=True, timeout=5)
    if result.returncode != code or result.stderr:
        raise ValueError(f"Unexpected response from {Path(command[0]).name} (exit {result.returncode})")
    return result.stdout


def example(work):
    reference = ["node"]
    # Node 20 needs this flag for the JSON reviver used by data.mjs.
    if run(["node", "--version"]).startswith(b"v20."):
        reference.append("--harmony-json-parse-with-source")
    reference.append("check.mjs")

    args = []
    for rule, cents in [("shop", 1), ("cart", 2)]:
        draft = rule + ".json"
        plan = run([*reference, draft, "--plan"])
        report = json.loads(run([sys.executable, "-I", "measure.py"], data=plan))
        rows = {row["id"]: row for row in report["results"]}
        rows["empty"]["actual"] = cents
        path = work / draft
        path.write_text(json.dumps(report), encoding="utf-8")
        args.extend(["--also", draft, "--results", path, "--target", "python"])

    def group(catalog, code):
        flags = ["catalog.blastospec", "--results", catalog, "--target", "python", *args, "--json"]
        summary = json.loads(run([*reference, *flags], code))
        if native := os.environ.get("BLASTO_SPEC_TEST_CLI"):
            binary = Path(native).resolve()
            if not binary.is_relative_to(SPEC.parent):
                raise ValueError("Use a native build in this checkout.")
            if json.loads(run([binary, "spec", "check", *flags], code)) != summary:
                raise ValueError("Native and reference summaries differ.")
        return summary

    # Isolate the effect of changing only the last catalog observation.
    saved = SPEC / "catalog-results.json"
    before = group(saved, 4)
    catalog = json.loads(saved.read_text(encoding="utf-8"))
    last = catalog["results"][-1]
    if last["id"] != "item-3" or last["actual"]["missing"] is not True:
        raise ValueError("Expected the final lookup to report a missing item.")
    last["actual"] = {"missing": 1}
    broken = work / "catalog.blastospec"
    broken.write_text(json.dumps(catalog), encoding="utf-8")
    after = group(broken, 1)
    verify(before, after)
    return after


def verify(before, after):
    common = {"file": "valid", "revision": 1, "target": "python"}
    ids = ["item-1", "item-2", "item-3"]
    lookup = {**common, "operation": "catalog.price.v1", "failed": []}
    good = {**lookup, "report": "examples-match", "passed": ids, "skipped": []}
    bad = {
        **lookup, "report": "invalid", "passed": [], "skipped": ids,
        "message": "Check this report separately with --results and --target.",
    }
    mismatch = {**common, "report": "mismatch", "failed": ["empty"], "skipped": []}
    shop = {**mismatch, "operation": "shop.price.v1", "passed": ["discount"]}
    cart = {**mismatch, "operation": "cart.total.v1", "passed": ["three", "free"]}
    if before != {"version": 1, "state": "mismatch", "checks": [good, shop, cart]}:
        raise ValueError("Expected both empty orders to fail with a valid catalog.")
    if after != {"version": 1, "state": "invalid", "checks": [bad, shop, cart]}:
        raise ValueError("Expected all catalog IDs skipped and both empty orders still failing.")


if __name__ == "__main__":
    scratch = SPEC.parent / ".scratch"
    try:
        scratch.mkdir(exist_ok=True)
        with TemporaryDirectory(dir=scratch, prefix="job_035-") as folder:
            summary = example(Path(folder))
    except (OSError, subprocess.TimeoutExpired, ValueError, LookupError, TypeError) as error:
        print(f"Could not verify the group. {error}", file=sys.stderr)
        sys.exit(2)
    print(json.dumps(summary))
    sys.exit(1)
