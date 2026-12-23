"""Run with python3 -I spec/job_045.py [--native PATH_TO_BLASTO]."""

import argparse
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent
BASE = SPEC / "catalog.blastospec"


def main():
    parser = argparse.ArgumentParser(description="Exercise an unanswered version 3 catalog proposal.")
    parser.add_argument("--native", type=Path, help="also check with this local Blasto binary")
    args = parser.parse_args()
    node = ["node"]
    # Node 20 needs this flag for the JSON reviver's context.source in data.mjs.
    if subprocess.check_output(["node", "--version"]).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    checkers = {"reference": [*node, SPEC / "check.mjs"]}
    if args.native:
        checkers["native"] = [args.native.resolve(), "spec", "check"]

    catalog = json.loads(BASE.read_bytes())
    if catalog["version"] != 3 or catalog["inputs"]["item"]["max"] != 3:
        raise SystemExit("Expected the version 3 catalog with item IDs through 3.")
    # Make room in the copy without removing any existing decision.
    catalog["inputs"]["item"]["max"] = 4
    draft = {
        "version": 3, "operation": catalog["operation"], "revision": catalog["revision"],
        "scenario": "item-4", "inputs": {"item": 4},
        "question": "What price, if any, should the studio show for item 4?",
    }
    scratch = SPEC.parent / ".scratch"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=scratch, prefix="spec-045-") as directory:
        copy = Path(directory) / "catalog.blastospec"
        copy.write_text(json.dumps(catalog), encoding="utf-8")

        def check(label, proposal, code, expected, *options):
            path = Path(directory) / f"{label}.json"
            path.write_text(json.dumps(proposal), encoding="utf-8")
            for name, command in checkers.items():
                result = subprocess.run(
                    [*command, copy, *options, "--proposal", path], capture_output=True, timeout=5
                )
                # Never print unchecked output, even on failure.
                if result.stderr or draft["question"].encode() in result.stdout:
                    raise SystemExit(f"{name} {label} produced unexpected text.")
                try:
                    reply = json.loads(result.stdout)
                except ValueError:
                    raise SystemExit(f"{name} {label} returned malformed JSON.") from None
                if result.returncode != code or reply != expected:
                    raise SystemExit(f"{name} {label} failed (exit {result.returncode}).")
            print(f"{label}  {expected['state']} (exit {code})")

        review = {"state": "review-needed", "scenario": "item-4", "changes": []}
        check("fresh", draft, 3, review)
        check("against-base", draft, 3,
              {**review, "changes": ["Review the baseline changes separately."]}, "--against", BASE)

        # Missing is allowed only as an output. Even a valid output cannot answer a proposal.
        missing = {"missing": True}
        for label, edit, message in [
            ("missing-marker", {"inputs": {"item": missing}}, "item needs a whole number from 1 to 4."),
            ("omitted-item", {"inputs": {}}, "Check fields in example inputs."),
            ("numeric-answer", {"expected": 0}, "Check fields in proposal."),
            ("missing-answer", {"expected": missing}, "Check fields in proposal."),
            ("answer-field", {"answer": 0}, "Check fields in proposal."),
        ]:
            check(label, {**draft, **edit}, 1, {"state": "invalid", "message": message})

    print("Checked " + " and ".join(checkers) + ". Item 4 remains open.")


if __name__ == "__main__":
    main()
