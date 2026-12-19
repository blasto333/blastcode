"""Check and run the four reviewed Blasto guide examples on native and WASI."""

import argparse
import json
from pathlib import Path
import subprocess
import tempfile


HERE = Path(__file__).resolve().parent
WASI_RUNNER = HERE.parents[2] / "tests/wasi.mjs"


def verify(cli, example):
    name = example["id"]
    expected = example["stdout"].encode("utf-8")
    with tempfile.TemporaryDirectory() as folder:
        source = Path(folder) / "main.blasto"
        source.write_bytes(example["blasto"].encode("utf-8"))

        def run(*args, allow_no_tests=False):
            result = subprocess.run(args, cwd=folder, stdin=subprocess.DEVNULL,
                                    capture_output=True, timeout=30)
            if allow_no_tests and result.returncode == 1:
                if json.loads(result.stdout).get("code") == "no_tests":
                    return
            if result.returncode:
                raise SystemExit(f"{name}: exit {result.returncode} for {args!r}\n"
                                 f"{result.stdout!r}\n{result.stderr!r}")
            return result.stdout

        run(cli, "check", source)
        for target in ([], ["--target", "wasm32-wasip1"]):
            label = "WASI" if target else "native"
            run(cli, "test", source, *target, "--json", allow_no_tests=True)
            artifact = Path(folder) / ("main.wasm" if target else "main")
            run(cli, "build", source, *target, "-o", artifact)
            runner = ["node", "--no-warnings", WASI_RUNNER] if target else []
            actual = run(*runner, artifact, *example["args"])
            if actual != expected:
                raise SystemExit(f"{name} ({label}): expected {expected!r}, got {actual!r}")
        print(f"{name} passed on native and WASI")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", type=Path, default=Path("target/release/blasto"))
    cli = parser.parse_args().blasto.resolve()
    examples = json.loads((HERE / "examples.json").read_text(encoding="utf-8"))
    if len(examples) != 4 or len({example["id"] for example in examples}) != 4:
        raise SystemExit("Expected four guide examples with distinct IDs")
    for example in examples:
        verify(cli, example)


if __name__ == "__main__":
    main()
