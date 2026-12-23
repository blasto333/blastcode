"""Run python3 -I spec/job_134.py to check odd and even medians together.

Set BLASTO_SPEC_TEST_CLI to a build in this checkout to also check native results.
"""

import json
import os
from pathlib import Path
from statistics import median
import subprocess
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent
SCRATCH = SPEC.parent / ".scratch"


def checkers():
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")  # data.mjs uses context.source
    commands = {"reference": [*node, SPEC / "check.mjs"]}
    if cli := os.environ.get("BLASTO_SPEC_TEST_CLI"):
        binary = Path(cli).resolve()
        if not binary.is_relative_to(SPEC.parent):
            raise SystemExit("Use a native build in this checkout.")
        commands["native"] = [binary, "spec", "check"]
    return commands


def measure(plan):
    """Measure only the answer-free plan. Never round an observation."""
    interface = {key: plan[key] for key in ("version", "operation", "revision", "inputs", "output")}
    results = []
    for case in plan["cases"]:
        value = median(case["inputs"].values())
        if value % 1:
            raise ValueError("Keep fractional medians in a separate rounding proposal.")
        results.append({**case, "actual": int(value)})
    return {**interface, "target": "python", "results": results}


def replay(folder, commands):
    def save(name, data):
        path = folder / f"{name}.json"
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    def check(code, expected, *args):
        for name, command in commands.items():
            run = subprocess.run([*command, *args, "--json"], capture_output=True, timeout=5)
            if run.stderr or run.returncode != code:
                raise SystemExit(f"{name} expected exit {code}, got {run.returncode} or diagnostics.")
            reply = json.loads(run.stdout)
            if json.dumps(reply, sort_keys=True) != json.dumps(expected, sort_keys=True):
                raise SystemExit(f"{name} returned an unexpected {expected.get('state', 'plan')} reply.")
        return reply

    # Single-call specs use named whole numbers. Each list position gets one input.
    def rule(parity, cases):
        bounds = {"min": 0, "max": 100, "unit": "points"}
        interface = dict(version=2, operation=f"median.{parity}.v1", revision=1,
                         inputs=dict.fromkeys(cases[0][1], bounds), output=bounds)
        examples = [dict(id=key, inputs=values, expected=answer, rule=text)
                    for key, values, answer, text in cases]
        spec = save(parity, dict(interface, purpose="Find the median score.", examples=examples))
        calls = [dict(id=key, inputs=values) for key, values, _, _ in cases]
        plan = check(0, dict(interface, cases=calls), spec, "--plan")
        summary = dict(file="valid", operation=interface["operation"], revision=1, target="python",
                       report="examples-match", passed=[row["id"] for row in calls], failed=[], skipped=[])
        return spec, measure(plan), summary

    odd, odd_report, odd_match = rule("odd", [
        ("odd-middle", dict(a=8, b=1, c=5), 5, "Use the middle score after sorting."),
        ("odd-repeat", dict(a=9, b=0, c=0), 0, "Count both zero scores."),
    ])
    even, even_report, even_match = rule("even", [
        ("even-middle", dict(a=8, b=1, c=12, d=4), 6, "Average the middle scores 4 and 8."),
        ("even-repeat", dict(a=3, b=9, c=3, d=0), 3, "Both middle scores are 3."),
    ])

    def group(code, state, left, right, first, second):
        check(code, dict(version=1, state=state, checks=[first, second]),
              odd, "--results", left, "--target", "python", "--also",
              even, "--results", right, "--target", "python")

    left = save("odd-results", odd_report)
    right = save("even-results", even_report)
    group(0, "examples-match", left, right, odd_match, even_match)
    print("Median feature matched 2 odd and 2 even examples (exit 0).")

    # The unsorted middle and the lower middle are both wrong for these decided cases.
    odd_report["results"][0]["actual"] = 1
    even_report["results"][0]["actual"] = 4
    wrong_odd = save("wrong-odd", odd_report)
    wrong_even = save("wrong-even", even_report)
    odd_failure = dict(odd_match, report="mismatch", passed=["odd-repeat"], failed=["odd-middle"])
    even_failure = dict(even_match, report="mismatch", passed=["even-repeat"], failed=["even-middle"])
    group(4, "mismatch", wrong_odd, right, odd_failure, even_match)
    group(4, "mismatch", left, wrong_even, odd_match, even_failure)
    print("Each mistaken result failed only its own example (exit 4).")

    # A stale last input invalidates the entire even report, including its earlier mismatch.
    even_report["results"][-1]["inputs"]["b"] = 10
    invalid = dict(even_match, report="invalid", passed=[], skipped=even_match["passed"],
                   message="Check this report separately with --results and --target.")
    group(1, "invalid", wrong_odd, save("stale-even", even_report), odd_failure, invalid)
    print("Stale even inputs skipped both even examples and kept the odd failure visible (exit 1).")

    # The middle pair 5 and 8 gives 6.5. Neither rounded value belongs in the group.
    draft = dict(version=2, operation="median.even.v1", revision=1, scenario="even-rounding",
                 inputs=dict(a=8, b=1, c=12, d=5),
                 question="How should a half-point median be reported in whole points?")
    if median(draft["inputs"].values()) != 6.5:
        raise SystemExit("The rounding example must still have a half-point median.")
    for guess in (6, 7):
        check(1, dict(state="invalid", message="Check fields in proposal."),
              even, "--proposal", save(f"answered-{guess}", dict(draft, expected=guess)))
    check(3, dict(state="review-needed", scenario="even-rounding", changes=[]),
          even, "--proposal", save("rounding", draft))
    print("Even rounding remains undecided (review-needed, exit 3).")


if __name__ == "__main__":
    commands = checkers()
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="median-") as work:
        replay(Path(work), commands)
    print("Reference and native agree." if "native" in commands else "Reference only. Native skipped.")
