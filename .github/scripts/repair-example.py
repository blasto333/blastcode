"""Test examples in CI or verify an owner-requested repair in a temporary copy."""
import argparse
import base64
import binascii
import difflib
import json
import os
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[2]
CLI = ROOT / "target/release/blasto"
EXAMPLES = ROOT / "examples"
DEMO = EXAMPLES / "cart.blasto"
EXTRA = EXAMPLES / "repair/cart.tests"
TARGETS = ["native", "wasm32-wasip1"]
# Only tracked, public examples are eligible. Never accept filenames from a PR title or comment.
PROJECTS = {
    "tickets": (EXAMPLES / "tickets.blasto", "seats", "test(seats(4, 2) === 6);"),
    "shop": (EXAMPLES / "migration/cart.blasto", "checkout", "test(checkout(5, 4) === 20);"),
    "web": (EXAMPLES / "web.blasto", "price", "test(price(20, 25) === 15);"),
    "gate": (EXAMPLES / "gate.blasto", None, None),
    "eligibility": (EXAMPLES / "eligibility.blasto", None, None),
}
HOSTED = ("openai", "anthropic", "gemini")


def require(ok, message):
    if not ok:
        raise SystemExit(message)


def run(*args):
    env = os.environ.copy()
    for key in ("BLASTO_ALERT_TOKEN", "BLASTO_REMOTE_KEY", "GH_TOKEN", "GITHUB_TOKEN"):
        env.pop(key, None)
    selected = args[args.index("--remote") + 1] if "--remote" in args else None
    for name in HOSTED:
        if name != selected:
            env.pop(name.upper() + "_API_KEY", None)
    process = subprocess.run([CLI, *args, "--json"], cwd=ROOT, capture_output=True, env=env,
                             stdin=subprocess.DEVNULL, timeout=120)
    require(process.returncode in (0, 1), "Blasto did not finish normally.")
    response = json.loads(process.stdout)
    require(response.get("ok") is (process.returncode == 0), "Inconsistent CLI response.")
    return response


def test(path):
    results = [run("test", path, "--release", *args)
               for args in ([], ["--target", TARGETS[1]])]
    require(results[0] == results[1], "Targets disagree. A maintainer must investigate.")
    data = results[0]
    require(data.get("tests", 0) > 0 and bool(data.get("failures")) != data["ok"],
            "Expected runnable examples. Check the original test suite.")
    return data


def sample(key):
    if key == "cart-demo":
        require(DEMO.resolve() == DEMO and EXTRA.resolve() == EXTRA, "Use the bundled cart example.")
        return DEMO, "total", EXTRA.read_text(encoding="utf-8")
    require(key in PROJECTS, "Choose a bundled example.")
    path, name, extra = PROJECTS[key]
    require(path.resolve() == path, "Use a regular repository example.")
    return path, name, extra


def summary(message):
    print(message)
    if filename := os.environ.get("GITHUB_STEP_SUMMARY"):
        with Path(filename).open("a", encoding="utf-8") as file:
            file.write(message + "\n\n")


def report_ci_failure(candidate):
    env = os.environ
    sha = env.get("GITHUB_SHA", "")
    if (candidate and env.get("GITHUB_EVENT_NAME") == "push"
            and env.get("GITHUB_REF") == "refs/heads/main"
            and env.get("GITHUB_REPOSITORY") == "blastoinc/blasto"
            and env.get("GITHUB_REPOSITORY_ID") == "1502668050"
            and re.fullmatch("[0-9a-f]{40}", sha)):
        path, name, _ = PROJECTS[candidate]
        summary(f"`{name}` in `{path.relative_to(ROOT)}` failed at `{sha}`. "
                "The owner can [run the example tests](https://github.com/blastoinc/blasto/actions/workflows/repair.yml) "
                "on the latest `main` and select **Try a fix**. Auto PR can open a draft for review.")
    raise SystemExit("Example tests failed. CI did not request a model or a repair.")


def check(suite, *, ci=False):
    require(suite in ("examples", "cart-demo"), "Unknown example suite.")
    require(not ci or suite == "examples", "CI only checks the working examples.")
    failures = []
    for key in PROJECTS if suite == "examples" else ["cart-demo"]:
        path, name, _ = sample(key)
        result = test(path)
        count = len(result["failures"])
        outcome = f"failed {count}" if count else f"passed {result['tests']}"
        summary(f"`{path.relative_to(ROOT)}` {outcome} of {result['tests']} tests on each target.")
        if count:
            # The local adapter uses the first failure. Skip unrelated helpers.
            first = result["failures"][0]["expr"]
            eligible = name and first.startswith(name + "(")
            failures.append((key, eligible))
    if not failures:
        summary("All examples passed. No model request.")
        return
    candidate = next((key for key, eligible in failures if eligible), None)
    # CI only reports failures. Only the manual workflow may emit a candidate.
    if ci:
        return report_ci_failure(candidate)
    require(os.environ.get("TRY_FIX") == "true", "Test failed. Try a fix was not selected.")
    require(candidate, "These examples need manual review. No repairable calculation failed.")
    # Emit only an allowlisted identifier, never program text, paths or test data.
    with Path(os.environ["GITHUB_OUTPUT"]).open("a", encoding="utf-8") as output:
        output.write("candidate=" + candidate + "\n")


def options(provider):
    if provider == "offline":
        return ["--reply", EXAMPLES / "repair/cart-reply.json"]
    if provider == "runner":
        return ["--provider", "openai", "--port", "18089", "--model", "blasto"]
    require(provider in HOSTED, "Unsupported provider.")
    prefix = provider.upper()
    model = os.environ.get("MODEL_ID", "").strip() or os.environ.get(prefix + "_MODEL", "").strip()
    require(model, f"Set {prefix}_MODEL in blasto-models or supply a Model ID.")
    require(os.environ.get(prefix + "_API_KEY"), f"Add {prefix}_API_KEY to blasto-models secrets.")
    return ["--remote", provider, "--model", model]


def verify(path, name, extra, provider):
    offline = provider in ("offline", "recheck")
    original = path.read_bytes()
    with TemporaryDirectory(prefix="blasto-check-") as directory:
        folder = Path(directory)
        program = folder / "example.blasto"
        program.write_bytes(original)
        hidden = folder / "extra.tests"
        hidden.write_text(extra, encoding="utf-8")
        before = test(program)
        require(not before["ok"], "Refusing to ask for a change to a passing example.")
        if provider == "recheck":
            # Treat the previous job's output as untrusted. Only the CLI can
            # authorize a replacement for this helper and exact source revision.
            encoded = os.environ.get("REPAIR_REPLY", "")
            require(0 < len(encoded) <= 22000, "Missing or oversized repair reply.")
            try:
                data = base64.b64decode(encoded, validate=True)
            except (binascii.Error, ValueError):
                raise SystemExit("Invalid encoded repair reply.") from None
            reply = folder / "reply.json"
            reply.write_bytes(data)
            args = ["--reply", reply]
        else:
            args = options(provider)

        result = run("fix", program, "--function", name, "--hidden-tests", hidden, "--apply", *args)
        require(result.get("status") == "verified" and result.get("targets") == TARGETS
                and result.get("applied") and result.get("model_called") is (not offline)
                and result.get("hidden_tests") == 1 and result.get("tests") == before["tests"],
                "No verified repair. Check the model response and the tests. No patch saved.")
        require(program.with_suffix(".blasto.bak").read_bytes() == original and
                hidden.read_text(encoding="utf-8") == extra and path.read_bytes() == original,
                "The source, backup or extra tests changed.")
        after = test(program)
        require(after["ok"] and after["tests"] == before["tests"], "Saved repair failed.")
        relative = path.relative_to(ROOT).as_posix()
        patch = "".join(difflib.unified_diff(
            original.decode().splitlines(keepends=True),
            program.read_bytes().decode().splitlines(keepends=True),
            fromfile="a/" + relative, tofile="b/" + relative))
        require(bool(patch), "Empty suggestion.")
        report = {"example": relative, "source_sha256": result["rev"],
                  "targets": TARGETS, "tests": after["tests"], "hidden_tests": 1,
                  "model_called": not offline, "demo": path == DEMO}
        reply = {key: result[key] for key in ("id", "rev", "replace")}
        return patch, report, reply, program.read_bytes()


def job_output(key, data):
    require(0 < len(data) <= 16384, "Draft PR data exceeds 16 KiB.")
    with Path(os.environ["GITHUB_OUTPUT"]).open("a", encoding="utf-8") as output:
        output.write(f"{key}={base64.b64encode(data).decode('ascii')}\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["ci", "check", "runner", "offline", "recheck", *HOSTED])
    parser.add_argument("example")
    args = parser.parse_args()
    if args.mode in ("ci", "check"):
        return check(args.example, ci=args.mode == "ci")
    path, name, extra = sample(args.example)
    require(name, "This file needs a maintainer to review it.")
    if args.mode == "recheck":
        require(args.example in PROJECTS, "The demo cannot become a draft PR.")
    patch, report, reply, changed = verify(path, name, extra, args.mode)
    if args.mode == "recheck":
        job_output("source", changed)
        summary(f"Rechecked the exact edit to `{report['example']}` without a model.")
        return
    if args.mode == "offline":
        print(json.dumps(report))
        return
    output = ROOT / "target/repair-review"
    output.mkdir(parents=True, exist_ok=False)
    (output / "suggestion.patch").write_text(patch, encoding="utf-8")
    (output / "report.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    summary(f"Verified a suggestion for `{report['example']}` with {args.mode}. "
            f"Blasto passed {report['tests']} original tests and one extra example "
            "on native and WASI builds. Only the temporary copy changed. "
            "Inspect the verified-repair artifact.")
    if path != DEMO:
        if os.environ.get("OPEN_PR") == "true":
            # The independent regression job keeps the failed run red.
            job_output("reply", json.dumps(reply, ensure_ascii=False).encode())
        else:
            raise SystemExit("A working example failed. Review the patch before merging.")


if __name__ == "__main__":
    main()
