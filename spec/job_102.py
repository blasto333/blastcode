"""Replay synthetic library loans with python3 -I spec/job_102.py.

Set BLASTO_SPEC_TEST_CLI to a build in this checkout to compare both checkers.
Each action succeeds independently. These examples only count open loans.
"""

import json
import os
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[1]
TARGET = "loan-demo"
CASES = {"one-open": 1, "two-open": 2}

# Change in open loans, rule text and two saved observations in case order.
RULES = {
    "checkout": (1, "Checking out another book adds one loan.", (2, 3)),
    "renew": (0, "Renewing a book keeps the same loan open.", (1, 2)),
    "return": (-1, "Returning a book closes one loan.", (0, 1)),
}

SINGLES = {
    "match": (0, dict(state="examples-match", target=TARGET, examples=2)),
    "wrong": (4, dict(state="mismatch", target=TARGET, failed=["one-open"])),
    "omitted": (0, dict(state="valid", examples=2)),
    "wrong-target": (1, dict(state="invalid", message="Wrong measurement target.")),
    "swapped": (1, dict(state="invalid", message="Check the file version, operation and revision.")),
    "stale": (1, dict(state="invalid", message=(
        "Different inputs for example two-open. Report used open=1, spec requires open=2."
    ))),
}

# Expected group exit and state, then the checkout, renew and return reports.
RUNS = [
    (0, "examples-match", "match", "match", "match"),
    (4, "mismatch", "wrong", "match", "wrong"),
    (2, "partial", "match", "omitted", "match"),
    (4, "mismatch", "omitted", "wrong", "match"),
    (1, "invalid", "wrong", "stale", "omitted"),
    (1, "invalid", "wrong-target", "match", "wrong"),
    (1, "invalid", "match", "wrong", "stale"),
    (1, "invalid", "swapped", "wrong", "swapped"),
    (0, "valid", "omitted", "omitted", "omitted"),
]


def fixtures(work, name):
    def save(suffix, data):
        path = work / f"{name}-{suffix}.json"
        with path.open("x", encoding="utf-8") as file:
            json.dump(data, file)
        return path

    delta, rule, saved = RULES[name]
    header = dict(version=2, operation=f"library.loan.{name}.v1", revision=1,
                  inputs={"open": dict(min=1, max=2, unit="loans")},
                  output=dict(min=0, max=3, unit="loans"))
    examples = [dict(id=key, rule=rule, inputs={"open": count}, expected=count + delta)
                for key, count in CASES.items()]
    draft = save("spec", dict(header, purpose="Count open library loans.", examples=examples))
    rows = [dict(id=key, inputs={"open": count}, actual=actual)
            for (key, count), actual in zip(CASES.items(), saved, strict=True)]
    report = dict(header, target=TARGET, results=rows)
    reports = {"match": save("match", report),
               "wrong-target": save("wrong-target", dict(report, target="other"))}
    rows[0]["actual"] = rows[1]["actual"]
    reports["wrong"] = save("wrong", report)
    # A stale last observation must also suppress the earlier wrong answer.
    rows[1]["inputs"]["open"] = 1
    reports["stale"] = save("stale", report)
    return draft, reports


def checkers():
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")  # JSON reviver context
    commands = {"reference": [*node, ROOT / "spec/check.mjs"]}
    if configured := os.environ.get("BLASTO_SPEC_TEST_CLI"):
        native = Path(configured).resolve()
        if not native.is_relative_to(ROOT) or not native.is_file():
            raise SystemExit("Use a native build in this checkout.")
        commands["native"] = [native, "spec", "check"]
    return commands


def same_result(left, right):
    # Preserve JSON types even where Python considers true equal to 1.
    return json.dumps(left, sort_keys=True) == json.dumps(right, sort_keys=True)


def separate(check, name, variant, draft, reports):
    args = [draft]
    if variant != "omitted":
        args.extend(["--results", reports[variant], "--target", TARGET])
    label = f"{name} ({variant})"
    code, expected = SINGLES[variant]
    reply = check(label, code, args)
    if not same_result(reply, expected):
        raise SystemExit(f"Unexpected separate result for {label}.")

    # Single checks give counts or failures. Expand them using the trusted IDs.
    item = dict(file="valid", operation=f"library.loan.{name}.v1", revision=1,
                passed=[], failed=[], skipped=[])
    if reply["state"] == "valid":
        item.update(report="skipped", skipped=list(CASES))
    elif reply["state"] == "invalid":
        item.update(report="invalid", target=TARGET, skipped=list(CASES),
                    message="Check this report separately with --results and --target.")
    else:
        failed = reply.get("failed", [])
        item.update(report=reply["state"], target=reply["target"], failed=failed,
                    passed=[key for key in CASES if key not in failed])
    return args, item


def replay(work):
    commands = checkers()

    def check(label, code, args):
        replies = []
        for checker, command in commands.items():
            run = subprocess.run([*command, *args, "--json"], capture_output=True, timeout=5)
            if run.returncode != code:
                raise SystemExit(f"{checker} {label} expected exit {code}, got {run.returncode}.")
            if run.stderr:
                raise SystemExit(f"Unexpected diagnostics from {checker} for {label}.")
            replies.append(json.loads(run.stdout))
        if not same_result(replies[0], replies[-1]):
            raise SystemExit(f"Native and reference disagree for {label}.")
        return replies[0]

    drafts, reports = {}, {}
    for name in RULES:
        drafts[name], reports[name] = fixtures(work, name)
    # Identical case IDs, inputs and targets cannot substitute for the right operation.
    reports["checkout"]["swapped"] = reports["return"]["match"]
    reports["return"]["swapped"] = reports["checkout"]["match"]
    for code, state, *variants in RUNS:
        pairs = list(zip(RULES, variants, strict=True))
        label = ", ".join(f"{name} {variant}" for name, variant in pairs)
        singles = [separate(check, name, variant, drafts[name], reports[name])
                   for name, variant in pairs]
        for order in (singles, singles[::-1]):
            args = []
            for flags, _ in order:
                if args:
                    args.append("--also")
                args.extend(flags)
            group = check(label, code, args)
            expected = dict(version=1, state=state, checks=[item for _, item in order])
            if not same_result(group, expected):
                raise SystemExit(f"Grouped and separate results disagree for {label}.")

        print(f"{label} — {state} (exit {code})")
        for name, (_, item) in zip(RULES, singles, strict=True):
            for status in ("failed", "skipped"):
                if item[status]:
                    print(f"  {status} {name} — {', '.join(item[status])}")
    print("Grouped and separate results agree in both orders.")
    print("Native and reference agree." if "native" in commands else "Reference only. Native skipped.")


if __name__ == "__main__":
    scratch = ROOT / ".scratch"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=scratch, prefix="job_102-") as directory:
        replay(Path(directory))
