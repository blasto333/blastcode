"""Reproduce one public numeric browser assertion on a trusted local Blasto checkout."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory


def require(ok, message):
    if not ok:
        raise SystemExit(message)


def read(path, limit):
    require(path.is_file() and not path.is_symlink(), "Use regular local files.")
    with path.open("rb") as stream:
        data = stream.read(limit + 1)
    require(0 < len(data) <= limit, "File empty or too large.")
    return data


def unique(fields):
    result = dict(fields)
    require(len(fields) == len(result), "Duplicate report field.")
    return result


def assertion(raw, name):
    report = json.loads(raw.decode("utf-8"), object_pairs_hook=unique)
    require(isinstance(report, dict) and set(report) == {"function", "inputs", "actual", "expected"},
            "Only function, inputs, actual and expected are allowed.")
    require(re.fullmatch(r"[a-zA-Z_][a-zA-Z0-9_]{0,63}", name) and report["function"] == name,
            "The function must match the one selected by the operator.")
    inputs, got, want = report["inputs"], report["actual"], report["expected"]
    require(isinstance(inputs, list) and 1 <= len(inputs) <= 8 and
            all(type(n) is int and 0 <= n < 2**32 for n in [*inputs, got, want]) and got != want,
            "Use 1 to 8 inputs and a failing assertion with unsigned 32-bit integers.")
    expr = f"{name}({', '.join(map(str, inputs))})"
    return expr, got, want


def run(cli, program, command, name, *args):
    # Never log subprocess output or run a command supplied by a browser.
    env = os.environ.copy()
    for key in ("BLASTO_ALERT_TOKEN", "BLASTO_REMOTE_KEY", "GH_TOKEN", "GITHUB_TOKEN",
                "OPENAI_API_KEY", "ANTHROPIC_API_KEY", "GEMINI_API_KEY"):
        env.pop(key, None)
    result = subprocess.run([cli, command, program, "--function", name, "--json", *args],
                            cwd=program.parent, env=env, capture_output=True, stdin=subprocess.DEVNULL,
                            timeout=160)
    require(result.returncode == 0, f"Blasto {command} rejected the example or proposal.")
    return json.loads(result.stdout)


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("source", type=Path, help="trusted .blasto program")
    parser.add_argument("report", type=Path, help="public numeric failure JSON")
    parser.add_argument("--function", required=True)
    parser.add_argument("--blasto", type=Path, required=True, help="trusted local CLI path")
    parser.add_argument("--out", type=Path, required=True, help="new request.json or candidate.blasto")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--reply", type=Path, help="revision-bound saved reply (offline)")
    mode.add_argument("--model", help="ask a trusted local Ollama server once")
    args = parser.parse_args()
    repair = args.reply is not None or args.model is not None
    suffix = ".blasto" if repair else ".json"
    require(args.source.suffix == ".blasto" and args.out.suffix == suffix
            and args.out.parent.is_dir() and not args.out.exists() and not args.out.is_symlink(),
            f"Choose a .blasto source and a new {suffix} output.")
    if args.model is not None:
        require(re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9_.:/-]{0,127}", args.model)
                and "://" not in args.model, "Invalid model ID.")
    name = args.function
    report = read(args.report, 2048)
    expr, got, want = assertion(report, name)
    cli = args.blasto.resolve(strict=True)
    original = read(args.source, 65536)
    case = f"\ntest({expr} === {want});\n".encode()
    revision = sha256(original + case).hexdigest()

    def unchanged():
        require(read(args.source, 65536) == original and read(args.report, 2048) == report,
                "Inputs changed. Start again.")

    with TemporaryDirectory() as temp:
        copy = Path(temp) / "example.blasto"
        copy.write_bytes(original + case)
        # Replay compares native and WASI results. The first failure must be
        # exactly the appended assertion, so earlier user tests must pass.
        request = run(cli, copy, "replay", name)
        expected = {"line": original.count(b"\n") + 2, "expr": expr,
                    "got": str(got), "want": str(want)}
        require(request.get("failure") == expected and request.get("rev") == revision
                and request.get("id") == name + ".body",
                "Could not reproduce exactly this browser failure on both targets.")
        data = (json.dumps(request, indent=2) + "\n").encode()
        if repair:
            if args.reply:
                saved = Path(temp) / "reply.json"
                saved.write_bytes(read(args.reply, 16384))
                options = ["--reply", saved]
            else:
                unchanged()
                options = ["--model", args.model]
            fixed = run(cli, copy, "fix", name, "--apply", *options)
            updated = copy.read_bytes()
            require(fixed.get("status") == "verified" and fixed.get("applied") is True
                    and fixed.get("model_called") is (args.model is not None)
                    and fixed.get("targets") == ["native", "wasm32-wasip1"]
                    and fixed.get("rev") == revision and fixed.get("id") == name + ".body"
                    and copy.with_suffix(".blasto.bak").read_bytes() == original + case
                    and updated.endswith(case), "No verified candidate.")
            data = updated[:-len(case)]

    unchanged()
    with os.fdopen(os.open(args.out, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600), "wb") as output:
        output.write(data)
    if repair:
        print("Candidate passed native and WASI tests. Review it and rerun the browser test.")
    else:
        print("Reproduced on native and WASI. Saved a local request. No model call.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, RecursionError, subprocess.TimeoutExpired):
        raise SystemExit("Could not read the files, run Blasto or save the result.") from None
