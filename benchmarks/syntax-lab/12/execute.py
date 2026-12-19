"""Compile and run only inspected fixtures or a specific, reviewed reply file in isolation."""
import argparse
import json
from pathlib import Path
import subprocess

from offline import evaluate
from plan import ARMS, HERE, cases, exercises, sha, variants, verify
from syntax import translate

ROOT = HERE.parents[2]
TARGETS = ("native", "wasi")


def measure(source, inputs, rust):
    runs = evaluate(source, inputs, ROOT / "target/release/blasto", rust, ROOT / "tests/wasi.mjs")
    outcome = {"source_sha256": sha(source)}
    for name in ("check", "doc", "native_build", "wasi_build"):
        if name in runs:
            result = runs[name]
            outcome[name] = result["returncode"]
            if result["returncode"]:
                outcome[name + "_diagnostic"] = (result["stdout"] or result["stderr"])[:500]
    for target in TARGETS:
        if target in runs:
            outcome[target] = runs[target]
    return outcome


def passed(run, expected):
    return run == {"returncode": 0, "stdout": expected + "\n", "stderr": ""}


def references(rust):
    for skill, key, _, row, _ in exercises():
        if skill == "repair":
            continue
        pair = variants(row["source"])
        normalized = [translate(pair[arm], arm) for arm in ARMS]
        if normalized != [pair["suffix"]] * 2:
            raise ValueError("translation drift " + key)
        saved = cases(row)
        # The arms now have byte-identical compiler inputs. Execute that input once.
        run = measure(normalized[0], [args for args, _ in saved], rust)
        if run.get("doc") != 0 or not all(
            target in run and all(passed(output, want)
                                  for output, (_, want) in zip(run[target], saved, strict=True))
            for target in TARGETS
        ):
            raise ValueError((key, run))
        yield dict(skill=skill, id=key, **run)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--references", action="store_true")
    mode.add_argument("--reviewed-sha256", help="SHA-256 of records.jsonl after manual inspection")
    parser.add_argument("--only", choices=["write", "repair"], help="run a single reviewed skill")
    parser.add_argument("out", type=Path, help="new JSONL path")
    args = parser.parse_args()
    if args.only and args.references:
        parser.error("--only selects replies, not references")
    verify()
    rust = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
    if args.references:
        stream = references(rust)
    else:
        from score import reviewed_runs
        stream = reviewed_runs(rust, args.reviewed_sha256, args.only)
    with args.out.open("x", encoding="utf-8") as out:
        for record in stream:
            print(json.dumps(record, sort_keys=True), file=out, flush=True)
            print(record["skill"], record["id"], record.get("arm", ""), flush=True)


if __name__ == "__main__":
    main()
