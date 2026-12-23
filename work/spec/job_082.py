"""Run with python3 -I spec/job_082.py. Set BLASTO_SPEC_TEST_CLI to also check a local build."""

import json
import os
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


HERE = Path(__file__).resolve().parent
SCRATCH = HERE.parent / ".scratch"
MARKER = "private082"

# Scenario length, spec operation length, proposal operation length, expected error.
CASES = [
    (47, 63, 63, None),
    (48, 63, 63, None),
    (47, 64, 64, None),
    (48, 64, 64, None),
    (49, 64, 64, "Check proposal ID and question."),
    # Matching overlong headers isolate the length check from the equality check.
    (48, 65, 65, "Check spec version and operation ID."),
    (48, 64, 65, "Check the file version, operation and revision."),
]


def check(label, command, expected_code, expected_reply):
    result = subprocess.run(command, capture_output=True, timeout=5)
    # Never include captured diagnostics in a failure, even if a checker leaks text.
    if MARKER.encode() in result.stdout or MARKER.encode() in result.stderr:
        raise SystemExit(f"{label} exposed question text")
    if result.stderr:
        raise SystemExit(f"{label} wrote unexpected diagnostics to stderr")
    if result.returncode != expected_code:
        raise SystemExit(f"{label} expected exit {expected_code}, got {result.returncode}")
    try:
        reply = json.loads(result.stdout)
    except ValueError:
        raise SystemExit(f"{label} returned malformed JSON") from None
    if reply != expected_reply:
        raise SystemExit(f"{label} did not match the expected {expected_reply['state']} response")


def main():
    node = ["node"]
    # Node 20 needs this flag for the reference checker's JSON.parse source checks.
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    checkers = {"reference": [*node, HERE / "check.mjs"]}
    native = os.environ.get("BLASTO_SPEC_TEST_CLI")
    if native:
        checkers["native"] = [Path(native).resolve(), "spec", "check"]

    room = json.loads((HERE / "room.blastospec").read_bytes())
    draft = json.loads((HERE / "room-proposal.json").read_bytes())
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job_082-") as tmp:
        spec_file = Path(tmp) / "room.blastospec"
        proposal_file = Path(tmp) / "proposal.json"
        for size, spec_size, draft_size, error in CASES:
            scenario = "full-".ljust(size, "s")
            spec = dict(room, operation="room.seats.".ljust(spec_size, "x"))
            proposal = dict(
                draft,
                operation="room.seats.".ljust(draft_size, "x"),
                scenario=scenario,
                question=f"{MARKER} {draft['question']}",
            )
            spec_file.write_text(json.dumps(spec), encoding="utf-8")
            proposal_file.write_text(json.dumps(proposal), encoding="utf-8")
            args = [spec_file, "--proposal", proposal_file, "--json"]
            if error:
                expected = {"state": "invalid", "message": error}
            else:
                expected = {"state": "review-needed", "scenario": scenario, "changes": []}
            for name, command in checkers.items():
                label = f"{name} scenario={size} operation={spec_size} draft={draft_size}"
                check(label, [*command, *args], 1 if error else 3, expected)

    print(f"{len(CASES)} proposal cases passed for {', '.join(checkers)}.")
    if not native:
        print("Native comparison skipped. Set BLASTO_SPEC_TEST_CLI to a local Blasto build.")


if __name__ == "__main__":
    main()
