"""Replay eight saved measurements offline with python3 -I spec/job_092.py.

Set BLASTO_SPEC_TEST_CLI to a local build to check both implementations.
Only the existing checkers run. All altered reports live under .scratch/.
"""

import json
import os
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent
SCRATCH = SPEC.parent / ".scratch"
STATES = {1: "invalid", 4: "mismatch", 2: "partial", 0: "examples-match"}

# Draft, independently chosen target and saved measurement in command order.
RULES = {
    "room": ("room.blastospec", "python", "room-results-v2.json"),
    "cart": ("website/cart.json", "blasto-browser", "website/cart-results.json"),
    "catalog": ("catalog.blastospec", "python", "catalog-results.json"),
    "tour-wasi": ("website/tour.blastospec", "blasto-wasi", "website/tour-blasto-wasi.blastospec"),
    "riders-native": ("tour-riders.blastospec", "blasto-native", "website/tour-riders-blasto-native.blastospec"),
    "greeting": ("website/greeting.json", "blasto-worker", "website/greeting-results.json"),
    "tour-native": ("website/tour.blastospec", "blasto-native", "website/tour-blasto-native.blastospec"),
    "riders-wasi": ("tour-riders.blastospec", "blasto-wasi", "website/tour-riders-blasto-wasi.blastospec"),
}


def checkers():
    # Node 20 needs the V8 flag for the JSON reviver's source argument.
    version = subprocess.check_output(["node", "--version"], text=True)
    flags = ["--harmony-json-parse-with-source"] if version.startswith("v20.") else []
    commands = {"reference": ["node", *flags, "check.mjs"]}
    if cli := os.environ.get("BLASTO_SPEC_TEST_CLI"):
        binary = Path(cli).resolve(strict=True)
        if not binary.is_relative_to(SPEC.parent):
            raise ValueError("Use a Blasto build in this checkout.")
        commands["native"] = [binary, "spec", "check"]
    else:
        print("Reference only. Native checker skipped (BLASTO_SPEC_TEST_CLI unset).")
    return commands


def verify(commands, label, args, code, expected):
    for name, command in commands.items():
        result = subprocess.run(
            [*command, *args, "--json"], cwd=SPEC, capture_output=True, timeout=5
        )
        if result.returncode != code:
            raise RuntimeError(f"{name} {label} expected exit {code}, got {result.returncode}")
        if result.stderr:
            raise RuntimeError(f"{name} {label} wrote unexpected diagnostics")
        reply = json.loads(result.stdout)
        # Single-file diagnostics can differ and contain input values.
        if code == 1 and "--also" not in args:
            reply.pop("message", None)
        if reply != expected:
            raise RuntimeError(f"{name} {label} returned an unexpected summary")


def load(path):
    return json.loads((SPEC / path).read_text(encoding="utf-8"))


def replay(commands, work):
    def save(name, data):
        path = work / name
        with path.open("x", encoding="utf-8") as file:
            json.dump(data, file)
        return path

    def wrong(name, observations):
        report = load(RULES[name][2])
        for row in report["results"]:
            if row["id"] in observations:
                row["actual"] = observations[row["id"]]
        return report

    entries = {}

    def set_entry(name, report=None, *, omitted=False, invalid=False, failed=()):
        draft, target, saved = RULES[name]
        spec = load(draft)
        ids = [row["id"] for row in spec["examples"]]
        args = [draft]
        item = dict(
            file="valid", operation=spec["operation"], revision=spec["revision"],
            report="skipped", passed=[], failed=[], skipped=ids,
        )
        if not omitted:
            args.extend(["--results", report or saved, "--target", target])
            item["target"] = target
        if omitted:
            code, single = 0, dict(state="valid", examples=len(ids))
        elif invalid:
            code, single = 1, dict(state="invalid")
            item.update(
                report="invalid", message="Check this report separately with --results and --target."
            )
        else:
            code = 4 if failed else 0
            single = dict(state=STATES[code], target=target)
            if failed:
                single["failed"] = list(failed)
            else:
                single["examples"] = len(ids)
            item.update(
                report=STATES[code], passed=[i for i in ids if i not in failed],
                failed=list(failed), skipped=[],
            )
        verify(commands, name, args, code, single)
        entries[name] = args, item

    def stage(label, code):
        ordered = [entries[name] for name in RULES]
        orders = (ordered, ordered[::-1], ordered[::2] + ordered[1::2])
        for number, order in enumerate(orders, 1):
            args, checks = [], []
            for options, item in order:
                if args:
                    args.append("--also")
                args.extend(options)
                checks.append(item)
            expected = dict(version=1, state=STATES[code], checks=checks)
            verify(commands, f"{label} order {number}", args, code, expected)
        counts = [f"{sum(len(item[key]) for _, item in ordered)} {key}"
                  for key in ("passed", "failed", "skipped")]
        print(f"{label:<24} {STATES[code]:<15} exit {code}    {', '.join(counts)}")

    # A stale final input invalidates even the earlier mismatches. Keep both
    # wrong totals when restoring the input. Failure IDs must be sorted.
    cart = wrong("cart", {"three": 16, "free": 1})
    wrong_cart = save("wrong-cart.json", cart)
    cart["results"][-1]["inputs"]["price"] = 8
    tour = wrong("tour-wasi", {"one-guide": 3})
    greeting = wrong("greeting", {"visit": 503})
    greeting["results"].reverse()

    set_entry("room")
    set_entry("cart", save("stale-cart.json", cart), invalid=True)
    set_entry("catalog", omitted=True)
    set_entry("tour-wasi", save("tour.json", tour), failed=["one-guide"])
    set_entry("riders-native", work / "absent.json", invalid=True)
    set_entry("greeting", save("greeting.json", greeting), failed=["visit"])
    set_entry("tour-native")
    set_entry("riders-wasi", omitted=True)
    stage("Mixed reports", 1)

    set_entry("cart", wrong_cart, failed=["free", "three"])
    stage("Cart input restored", 1)
    set_entry("riders-native")
    stage("Missing file supplied", 4)
    set_entry("cart")
    stage("Cart totals corrected", 4)
    set_entry("tour-wasi")
    stage("Tour count corrected", 4)
    set_entry("greeting")
    stage("Visit corrected", 2)
    set_entry("catalog")
    stage("Catalog supplied", 2)
    set_entry("riders-wasi")
    stage("WASI riders supplied", 0)
    print(f"Verified individual checks and three group orders with {' and '.join(commands)}.")


if __name__ == "__main__":
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job_092-") as directory:
        replay(checkers(), Path(directory))
