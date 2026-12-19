"""Ask Blasto for a proposed change in a temporary copy, never in the checkout."""
import argparse
import difflib
import json
import os
from pathlib import Path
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
    "tickets": (EXAMPLES / "tickets.blasto", "seats", "test seats(4, 2) == 6"),
    "shop": (EXAMPLES / "migration/cart.blasto", "checkout", "test checkout(5, 4) == 20"),
    "web": (EXAMPLES / "web.blasto", "price", "test price(20, 25) == 15"),
    "gate": (EXAMPLES / "gate.blasto", None, None),
    "eligibility": (EXAMPLES / "eligibility.blasto", None, None),
}
HOSTED = ("openai", "anthropic", "gemini")


def require(ok, message):
    if not ok:
        raise SystemExit(message)


def run(*args):
    env = os.environ.copy()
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


def check(suite):
    require(suite in ("examples", "cart-demo"), "Unknown example suite.")
    failures = []
    for key in PROJECTS if suite == "examples" else ["cart-demo"]:
        path, name, _ = sample(key)
        result = test(path)
        count = len(result["failures"])
        summary(f"`{path.relative_to(ROOT)}` passed {result['tests'] - count} of "
                f"{result['tests']} tests on each target.")
        if count:
            # The local adapter uses the first failure. Skip unrelated helpers.
            first = result["failures"][0]["expr"]
            eligible = name and first.startswith(name + "(")
            failures.append((key, eligible))
    if not failures:
        summary("All examples passed. No model request.")
        return
    require(os.environ.get("TRY_FIX") == "true", "Test failed. Try a fix was not selected.")
    candidate = next((key for key, eligible in failures if eligible), None)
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
    offline = provider == "offline"
    original = path.read_bytes()
    with TemporaryDirectory(prefix="blasto-check-") as directory:
        folder = Path(directory)
        program = folder / "example.blasto"
        program.write_bytes(original)
        hidden = folder / "extra.tests"
        hidden.write_text(extra, encoding="utf-8")
        before = test(program)
        require(not before["ok"], "Refusing to ask for a change to a passing example.")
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
        return patch, {"example": relative, "source_sha256": result["rev"],
                       "targets": TARGETS, "tests": after["tests"], "hidden_tests": 1,
                       "model_called": not offline, "demo": path == DEMO}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["check", "runner", "offline", *HOSTED])
    parser.add_argument("example")
    args = parser.parse_args()
    if args.mode == "check":
        return check(args.example)
    path, name, extra = sample(args.example)
    require(name, "This file needs a maintainer to review it.")
    patch, report = verify(path, name, extra, args.mode)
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
    # A proposed correction can never turn a real regression green.
    require(path == DEMO, "A working example failed. Review the patch before merging.")


if __name__ == "__main__":
    main()
