"""Run with python3 -I spec/job_042.py. Set BLASTO_SPEC_TEST_CLI for a local build."""

import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent
ROOT = SPEC.parent
BASE = SPEC / "room.blastospec"


def checkers():
    node = ["node"]
    if subprocess.check_output(["node", "--version"]).startswith(b"v20."):
        # The reference parser uses the original JSON token to validate integers.
        node.append("--harmony-json-parse-with-source")
    yield "reference", [*node, SPEC / "check.mjs"]

    configured = os.environ.get("BLASTO_SPEC_TEST_CLI")
    native = Path(configured) if configured else ROOT / "target/release/blasto"
    if configured or native.is_file():
        yield "native", [native.resolve(), "spec", "check"]
    else:
        print("Native checker skipped. No local build was found.")


def exercise(directory):
    def save(name, data):
        path = directory / name
        with path.open("x", encoding="utf-8") as file:
            json.dump(data, file)
        return path

    room = json.loads(BASE.read_text(encoding="utf-8"))
    remaining = [row for row in room["examples"] if row["id"] != "two"]
    candidate = save("revision.json", {**room, "revision": 2, "examples": remaining})

    # Use saved observations, independent of the candidate's expected answers.
    saved = json.loads((SPEC / "room-results-v2.json").read_text(encoding="utf-8"))
    start = [row for row in saved["results"] if row["id"] == "start"]
    report = {**saved, "revision": 2, "results": start}
    before = save("before.json", {**report, "target": "before"})
    after = save("after.json", {**report, "target": "after"})
    stale = save("stale.json", {**report, "target": "after", "revision": 1})
    extra = save("extra.json", {**saved, "target": "after", "revision": 2})

    against = ["--against", BASE]
    review = {
        "state": "review-needed",
        "changes": ["Changed revision from 1 to 2.", "Removed two (guests=2 → 3)."],
    }
    commands = dict(checkers())

    def check(code, expected, *args):
        for name, command in commands.items():
            result = subprocess.run(
                [*command, candidate, *args], capture_output=True, timeout=5
            )
            if result.returncode != code:
                raise AssertionError(f"{name} {args} expected exit {code}, got {result.returncode}")
            if result.stderr or json.loads(result.stdout) != expected:
                raise AssertionError(f"{name} {args} returned unexpected output")

    # Review happens before replay, so establish the matches separately.
    for target, path in [("before", before), ("after", after)]:
        single = ["--results", path, "--target", target]
        check(0, {"state": "examples-match", "target": target, "examples": 1}, *single)
        check(3, review, *against, *single)
    pair = ["--compare", "before", before, "after"]
    check(0, {
        "state": "examples-match", "examples": 1,
        "sourceTarget": "before", "candidateTarget": "after",
    }, *pair, after)
    check(3, review, *against)
    check(3, review, *against, *pair, after)
    check(3, {"state": "review-needed"}, *against, "--plan")

    for invalid, message in [
        (stale, "Check the file version, operation and revision."),
        (extra, "Provide exactly one result per example."),
    ]:
        check(1, {"state": "invalid", "message": message}, *pair, invalid)
    print(f"{' and '.join(commands)} passed. Both reports match start. Removing two needs review. Plan withheld.")


if __name__ == "__main__":
    scratch = ROOT / ".scratch"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=scratch, prefix="job_042-") as work:
        exercise(Path(work))
