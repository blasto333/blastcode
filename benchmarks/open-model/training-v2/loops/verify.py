"""Check only the reviewed loop training programs on native and WASI."""
import argparse
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]


def load_programs():
    rows = json.loads((HERE / "read-train.json").read_text(encoding="utf-8"))
    if not isinstance(rows, list) or len(rows) != 48:
        raise ValueError("expected 48 programs")
    ids = set()
    sources = set()
    for index, row in enumerate(rows, 1):
        if not isinstance(row, dict) or row.keys() != {"id", "kind", "task", "source", "cases"}:
            raise ValueError(f"row {index}: invalid fields")
        name = row["id"]
        if not isinstance(name, str) or not name.strip() or name in ids:
            raise ValueError(f"row {index}: missing or duplicate id {name!r}")
        ids.add(name)
        if row["kind"] != "read" or row["task"] != "":
            raise ValueError(f"{name}: expected a reading program with an empty task")
        source = row["source"]
        if not isinstance(source, str) or not source.strip() or source.strip() in sources:
            raise ValueError(f"{name}: missing or duplicate source")
        sources.add(source.strip())
        if not isinstance(row["cases"], list) or len(row["cases"]) != 3:
            raise ValueError(f"{name}: expected three cases")
        inputs = set()
        for case in row["cases"]:
            if not isinstance(case, list) or len(case) != 2:
                raise ValueError(f"{name}: expected [arguments, output]")
            args, output = case
            if not isinstance(args, list) or not all(isinstance(arg, str) for arg in args):
                raise ValueError(f"{name}: arguments must be a list of strings")
            if tuple(args) in inputs:
                raise ValueError(f"{name}: repeated arguments {args!r}")
            inputs.add(tuple(args))
            if not isinstance(output, str) or not output or output.endswith("\n"):
                raise ValueError(f"{name}: expected printed lines without the final newline")
    return rows


def check_cases(command, cases, target, folder):
    for args, output in cases:
        run = subprocess.run([*command, *args], cwd=folder, stdin=subprocess.DEVNULL,
                             capture_output=True, timeout=10)
        expected = (output + "\n").encode("utf-8")
        if run.returncode or run.stderr or run.stdout != expected:
            raise ValueError(f"{target} {args!r}: expected {expected!r}, got {run.stdout!r}, "
                             f"exit {run.returncode}, stderr {run.stderr!r}")


def verify(blasto, row, folder):
    def compile_step(*args):
        subprocess.run([blasto, *args], check=True, cwd=folder, stdin=subprocess.DEVNULL,
                       stdout=subprocess.DEVNULL, timeout=60)

    source = folder / "main.blasto"
    source.write_text(row["source"], encoding="utf-8")
    compile_step("check", source)

    native = folder / "main"
    compile_step("build", source, "-o", native)
    check_cases([native], row["cases"], "native", folder)

    wasm = folder / "main.wasm"
    compile_step("build", source, "--target", "wasm32-wasip1", "-o", wasm)
    runner = ["node", "--no-warnings", ROOT / "tests/wasi.mjs", wasm]
    check_cases(runner, row["cases"], "WASI", folder)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", type=Path, default=ROOT / "target/release/blasto")
    args = parser.parse_args()
    rows = load_programs()
    for row in rows:
        try:
            with TemporaryDirectory() as folder:
                verify(args.blasto.resolve(), row, Path(folder))
        except (OSError, subprocess.SubprocessError, ValueError) as error:
            raise SystemExit(f"{row['id']}: {error}") from error
    cases = sum(len(row["cases"]) for row in rows)
    print(f"{len(rows)} programs passed: {cases} native cases and {cases} WASI cases")


if __name__ == "__main__":
    main()
