"""Run python3 -I spec/job_075.py [--native .scratch/target/release/blasto]."""

import argparse
import json
import subprocess
import tempfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]


def exercise(directory, checkers):
    def save(name, data):
        path = directory / (name + ".json")
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    def check(label, code, expected, *args):
        for engine, command in checkers.items():
            run = subprocess.run([*command, *args], capture_output=True, text=True, timeout=5)
            reply = json.loads(run.stdout) if run.stdout else None
            if run.returncode != code or run.stderr or reply != expected:
                raise SystemExit(
                    f"{engine} {label} failed (exit {run.returncode})\n"
                    f"{run.stdout}{run.stderr}\nExpected exit {code} and {expected}"
                )
        print(f"OK  {label} (exit {code})", reply.get("message", ""))
        return reply

    def invalid(message):
        return {"state": "invalid", "message": message}

    # Both declarations and arguments put bin_l before bin_d. Their orders differ.
    names = [f"bin_{letter}" for letter in "ponmlkjihgfedcba"]
    values = dict(zip(names, range(1, 17), strict=True))
    bound = {"min": 0, "max": 16, "unit": "items"}
    ranges = {key: bound for key in names[1:] + names[:1]}
    interface = {
        "version": 2, "operation": "bins.total.v1", "revision": 1,
        "inputs": ranges, "output": {"min": 0, "max": 256, "unit": "items"},
    }
    case = {"id": "stock", "inputs": values}
    example = {**case, "rule": "Add the counts in all sixteen bins.", "expected": 136}
    spec = {**interface, "purpose": "Count items in storage.", "examples": [example]}
    draft = save("bins", spec)
    plan = check("16 named inputs, no answers", 0, {**interface, "cases": [case]},
                 draft, "--plan")

    # Save a synthetic observation from the plan, with both maps in a new order.
    call, = plan.pop("cases")
    arguments = dict(sorted(call["inputs"].items()))
    result = {"id": call["id"], "inputs": arguments, "actual": sum(arguments.values())}
    report = {**plan, "inputs": dict(sorted(plan["inputs"].items())),
              "target": "synthetic", "results": [result]}

    def replay(label, data, code, expected):
        check(label, code, expected, draft, "--results", save(label, data), "--target", "synthetic")

    replay("reordered", report, 0, {"state": "examples-match", "target": "synthetic", "examples": 1})

    # Supply the extra value too, so only the declaration limit can reject this plan.
    wide = {**ranges, "bin_q": bound}
    extra = {**example, "inputs": {**values, "bin_q": 0}}
    oversized = {**spec, "inputs": wide, "examples": [extra]}
    check("17 declared inputs", 1, invalid("Use up to 16 named inputs."),
          save("oversized", oversized), "--plan")
    fields = invalid("Check fields in example inputs.")
    check("17 example arguments", 1, fields, save("extra", {**spec, "examples": [extra]}), "--plan")
    replay("extra-range", {**report, "inputs": wide}, 1,
           invalid("The reported names, limits, units or missing value policy differ from the spec."))

    def changed_arguments(inputs):
        return {**report, "results": [{**result, "inputs": inputs}]}

    replay("extra-argument", changed_arguments({**arguments, "bin_q": 0}), 1, fields)
    incomplete = {k: v for k, v in arguments.items() if k not in ("bin_l", "bin_d")}
    replay("missing-two", changed_arguments(incomplete), 1,
           invalid("Missing input bin_d for example stock."))

    # The sum stays correct when the first and last bins trade counts.
    swapped = {**arguments, "bin_a": arguments["bin_p"], "bin_p": arguments["bin_a"]}
    replay("swapped-values", changed_arguments(swapped), 1, invalid(
        "Different inputs for example stock. Report used bin_a=1, spec requires bin_a=16. "
        "Report used bin_p=16, spec requires bin_p=1."
    ))


def main():
    parser = argparse.ArgumentParser(description="Check the single-call input limit offline.")
    parser.add_argument("--native", type=Path, help="also check with a local Blasto build")
    args = parser.parse_args()
    node = ["node"]
    if subprocess.check_output(["node", "--version"], text=True).startswith("v20."):
        node.append("--harmony-json-parse-with-source")
    checkers = {"reference": [*node, ROOT / "spec/check.mjs"]}
    if args.native:
        native = args.native.resolve()
        if not native.is_relative_to(ROOT) or not native.is_file():
            parser.error("Supply a Blasto binary from this checkout.")
        checkers["native"] = [native, "spec", "check"]
    print("Checking with " + " and ".join(checkers))
    scratch = ROOT / ".scratch"
    scratch.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=scratch, prefix="job_075-") as tmp:
        exercise(Path(tmp), checkers)


if __name__ == "__main__":
    main()
