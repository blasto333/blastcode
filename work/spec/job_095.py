"""Run with python3 -I spec/job_095.py. Set BLASTO_SPEC_TEST_CLI for a local build."""

import json
import os
import subprocess
import tempfile
from pathlib import Path


SPEC = Path(__file__).resolve().parent
ROOT = SPEC.parent
BASE = SPEC / "shop.blastospec"
MARKER = "synthetic-private-095"


def checkers():
    # Node 20 needs an explicit flag for the JSON reviver used by data.mjs.
    node = ["node"]
    if subprocess.check_output(["node", "--version"]).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    yield "reference", [*node, SPEC / "check.mjs"]

    configured = os.environ.get("BLASTO_SPEC_TEST_CLI")
    native = (ROOT / (configured or "target/release/blasto")).resolve()
    if not native.is_relative_to(ROOT):
        raise SystemExit("Use a native build from this checkout.")
    if native.is_file():
        yield "native", [native, "spec", "check"]
    elif configured:
        raise SystemExit("The configured native build is missing.")
    else:
        print("Native comparison skipped (no local build).")


def verify(name, command, candidate, invalid, plan):
    def check(label, code, expected, *args):
        result = subprocess.run([*command, *args], capture_output=True, timeout=5)
        # Never print checker output on failure, even if it contains the rule.
        if MARKER.encode() in result.stdout or MARKER.encode() in result.stderr:
            raise SystemExit(f"{name} {label} echoed private text.")
        try:
            reply = json.loads(result.stdout)
        except ValueError:
            raise SystemExit(f"{name} {label} did not return valid JSON.") from None
        if result.returncode != code or result.stderr or reply != expected:
            raise SystemExit(f"{name} {label} returned an unexpected response (exit {result.returncode}).")

    against = [candidate, "--against", BASE]
    pending = {"state": "review-needed"}
    review = {**pending, "changes": ["Changed rule text for example discount."]}
    check("review", 3, review, *against)
    check("review with saved results", 3, review, *against, "--results", SPEC / "results.json")
    check("baseline plan", 0, plan, BASE, "--plan")
    check("candidate plan", 0, plan, candidate, "--plan")
    check("blocked plan", 3, pending, *against, "--plan")

    for scenario, file in [("full", "proposal.json"), ("rounding", "rounding-proposal.json")]:
        proposal = ["--proposal", SPEC / file]
        reply = {**pending, "scenario": scenario, "changes": []}
        check(scenario, 3, reply, candidate, *proposal)
        reply["changes"] = ["Review the baseline changes separately."]
        check(f"{scenario} with baseline", 3, reply, *against, *proposal)

    bad_rule = {"state": "invalid", "message": "Use a unique example ID and a short rule."}
    check("multiline rule", 1, bad_rule, invalid, "--against", BASE, "--plan")
    check("report as proposal", 1, {"state": "invalid", "message": "Check fields in proposal."},
          *against, "--proposal", SPEC / "results.json")
    print(f"{name} passed shop wording, plan, proposal and invalid input checks.")


def main():
    shop = json.loads(BASE.read_bytes())
    plan = {key: shop[key] for key in ("operation", "revision", "inputs", "output")}
    plan["version"] = 2
    plan["cases"] = [{"id": row["id"], "inputs": row["inputs"]} for row in shop["examples"]]

    scratch = ROOT / ".scratch"
    scratch.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=scratch, prefix="job-095-") as work:
        candidate = Path(work) / "candidate.json"
        invalid = Path(work) / "multiline.json"
        discount = next(row for row in shop["examples"] if row["id"] == "discount")
        note = json.dumps({"note": MARKER})
        discount["rule"] = f'At 20% off, a "five-dollar" order costs four dollars. {note}'
        candidate.write_text(json.dumps(shop), encoding="utf-8")
        discount["rule"] += "\n"
        invalid.write_text(json.dumps(shop), encoding="utf-8")
        for name, command in checkers():
            verify(name, command, candidate, invalid, plan)


if __name__ == "__main__":
    main()
