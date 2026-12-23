"""Run python3 -I spec/job_150.py to replay synthetic palindrome reports.

Add --native to compare the reference with .scratch/target/debug/blasto.
"""

import argparse
import json
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


HERE = Path(__file__).resolve().parent
SCRATCH = HERE.parent / ".scratch"
# Spec v2 accepts integer inputs. Both modes use the same word lookup.
WORDS = {1: "Level", 2: "level", 3: "lever", 4: "ßs"}
INTERFACE = {
    "version": 2, "operation": "example.palindrome.v1", "revision": 1,
    "inputs": {
        "word": {"min": 1, "max": len(WORDS), "unit": "word_id"},
        "fold": {"min": 0, "max": 1, "unit": "flag"},
    },
    "output": {"min": 0, "max": 1, "unit": "flag"},
}


def example(name, word, fold, expected):
    mode = "after case folding" if fold else "with case preserved"
    return {"id": name, "rule": f"Check whether {WORDS[word]} reads the same backwards {mode}.",
            "inputs": {"word": word, "fold": fold}, "expected": expected}


EXAMPLES = [
    example("case-sensitive", 1, 0, 0),
    example("case-insensitive", 1, 1, 1),
    example("exact-match", 2, 0, 1),
    example("folded-match", 2, 1, 1),
    example("exact-nonmatch", 3, 0, 0),
    example("folded-nonmatch", 3, 1, 0),
    example("exact-sharp-s", 4, 0, 0),
    example("folded-sharp-s", 4, 1, 1),  # Full folding turns ßs into sss.
]


def measure(case):
    inputs = case["inputs"]
    text = WORDS[inputs["word"]]
    if inputs["fold"]:
        text = text.casefold()
    return {**case, "actual": int(text == text[::-1])}


def replay(work, checkers):
    def save(name, data):
        path = work / f"{name}.json"
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    draft = save("spec", {**INTERFACE, "purpose": "Check palindromes in both modes.", "examples": EXAMPLES})

    def check(code, expected, *args):
        for command in checkers:
            run = subprocess.run([*command, draft, *args], capture_output=True, timeout=5)
            reply = json.loads(run.stdout)
            # A boolean in a plan must not compare equal to an integer flag.
            if (run.returncode != code or run.stderr or
                    json.dumps(reply, sort_keys=True) != json.dumps(expected, sort_keys=True)):
                raise AssertionError(f"{command[0]} {args} expected {code} {expected}, "
                                     f"got {run.returncode} {reply}")
        return reply

    cases = [{"id": row["id"], "inputs": row["inputs"]} for row in EXAMPLES]
    plan = check(0, {**INTERFACE, "cases": cases}, "--plan")
    results = [measure(case) for case in plan["cases"]]

    def report(name, rows, code, **expected):
        path = save(name, {**INTERFACE, "target": "python", "results": rows})
        check(code, expected, "--results", path, "--target", "python")

    # Order is irrelevant. Each ID must keep its own arguments and result.
    report("reversed", results[::-1], 0, state="examples-match", target="python", examples=len(cases))
    for row in results:
        wrong = [{**r, "actual": 1 - r["actual"]} if r["id"] == row["id"] else r for r in results]
        report("wrong-" + row["id"], wrong, 4, state="mismatch", target="python", failed=[row["id"]])

    # Switching the answers is a mismatch. Switching the IDs breaks the input binding.
    by_id = {row["id"]: row for row in results}
    sensitive = by_id.pop("case-sensitive")
    insensitive = by_id.pop("case-insensitive")
    controls = list(by_id.values())
    swapped = [{**sensitive, "actual": insensitive["actual"]}, {**insensitive, "actual": sensitive["actual"]}]
    report("swapped-answers", [*swapped, *controls], 4, state="mismatch", target="python",
           failed=["case-insensitive", "case-sensitive"])
    renamed = [{**sensitive, "id": insensitive["id"]}, {**insensitive, "id": sensitive["id"]}]
    report("swapped-ids", [*renamed, *controls], 1, state="invalid",
           message="Different inputs for example case-insensitive. Report used fold=0, spec requires fold=1.")
    report("duplicate", [sensitive, sensitive, *controls], 1, state="invalid",
           message="Unknown or repeated result ID.")
    report("missing", [insensitive, *controls], 1, state="invalid",
           message="Provide exactly one result per example.")
    bad_mode = {**insensitive, "inputs": {**insensitive["inputs"], "fold": True}}
    report("bad-mode", [*controls, sensitive, bad_mode], 1, state="invalid",
           message="fold needs a whole number from 0 to 1.")

    for row in results:
        word = WORDS[row["inputs"]["word"]]
        print(f"{row['id']}  {word}  palindrome={bool(row['actual'])}")
    print("Each wrong answer failed its own ID. Swapped answers failed both IDs.")
    print("Swapped, duplicate and missing IDs and a boolean fold flag were rejected.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", action="store_true")
    args = parser.parse_args()
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    commands = [[*node, HERE / "check.mjs"]]
    if args.native:
        binary = SCRATCH / "target/debug/blasto"
        if not binary.is_file():
            parser.error("Build .scratch/target/debug/blasto first.")
        commands.append([binary, "spec", "check"])
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job-150-") as directory:
        replay(Path(directory), commands)
    print("Reference and native agreed." if args.native else "Reference only.")
