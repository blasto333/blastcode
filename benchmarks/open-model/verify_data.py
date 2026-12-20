"""Check reviewed training examples and reference programs. Never run model replies."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent


def rows(file):
    tasks = json.loads((HERE / file).read_text(encoding="utf-8"))
    if len(set(t["id"] for t in tasks)) != len(tasks):
        raise ValueError(f"Duplicate ID in {file}")
    return tasks


def verify(cli, task, root):
    source = root / "input.blasto"
    source.write_text(task["source"], encoding="utf-8")
    cases = task["cases"] if "cases" in task else [[task["args"], task["expected"]]]
    for wasm in (False, True):
        program = root / ("program.wasm" if wasm else "program")
        flags = ["--target", "wasm32-wasip1"] if wasm else []
        runner = ["node", "--no-warnings", HERE.parents[1] / "tests/wasi.mjs"] if wasm else []
        subprocess.run([cli, "build", source, *flags, "-o", program], cwd=root, check=True,
                       stdout=subprocess.DEVNULL, timeout=60)
        if any(line.lstrip().startswith(("test(", "test.each(", "/// test(")) for line in task["source"].splitlines()):
            subprocess.run([cli, "test", source, *flags], check=True, cwd=root,
                           stdout=subprocess.DEVNULL, timeout=60)
        for args, expected in cases:
            result = subprocess.run([*runner, program, *args], check=True, cwd=root,
                                    stdin=subprocess.DEVNULL, capture_output=True, timeout=10)
            if result.stdout != (expected + "\n").encode() or result.stderr:
                raise ValueError(f"Incorrect output in {task['id']} on {'WASI' if wasm else 'native'}")
    return len(cases)


if __name__ == "__main__":
    from generate import live_path
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", type=Path, required=True)
    suite = parser.add_mutually_exclusive_group()
    suite.add_argument("--fresh-v2", action="store_true", help="Check the independent follow-up on both targets")
    suite.add_argument("--focus", action="store_true", help="Check new training and evaluation data on both targets")
    suite.add_argument("--cards", action="store_true", help="Run only the short examples and check all sets for overlap")
    args = parser.parse_args()
    fresh_v2 = ("fresh-reading-v2/reading.json", "fresh-writing-v2/tasks.json")
    seen = set()
    for file in ("reading.json", "fresh-reading.json", "blind-reading.json",
                 "blind-writing.json", "text-writing.json", "text-transfer.json",
                 "paired-reading.json", "paired-writing.json", "print-writing.json",
                 "labels-reading.json", "labels-writing.json", "spacing-writing.json",
                 "mixed-reading.json", "mixed-writing.json", "header-writing.json",
                 "compose-reading.json", "compose-writing.json", "cards-reading.json", "cards-writing.json",
                 "focus-train.json", "focus-reading.json", "focus-writing.json",
                 "train.json", "read-train.json", "text-train.json", *fresh_v2):
        tasks = rows(live_path(HERE / file))
        selected = (file in fresh_v2 if args.fresh_v2 else
                    file.startswith("focus-") if args.focus else not args.cards or file.startswith("cards-"))
        count = 0
        for task in tasks:
            key = task["source"].strip()
            if key in seen:
                raise ValueError(f"Source reused in {file} at {task['id']}")
            seen.add(key)
            if selected:
                with tempfile.TemporaryDirectory() as tmp:
                    count += verify(args.blasto.resolve(), task, Path(tmp))
        if selected:
            print(file, len(tasks), "programs,", count, "cases per target", flush=True)
