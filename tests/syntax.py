"""Run the reviewed core syntax examples unchanged on native and WASI."""

import argparse
import json
from pathlib import Path
import subprocess
import tempfile


HERE = Path(__file__).resolve().parent
BASELINE = HERE.parent / "verification/syntax/v1.json"


def check_case(cli, case, accepted):
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "main.blasto"
        source = ("\n".join(case["source"]) + "\n").encode("utf-8")
        path.write_bytes(source)

        def run(*args, status=0):
            result = subprocess.run(args, cwd=folder, capture_output=True,
                                    stdin=subprocess.DEVNULL, timeout=30)
            if path.read_bytes() != source:
                raise SystemExit(f"{case['name']}: changed the source file")
            if result.returncode != status:
                raise SystemExit(f"{case['name']}: unexpected exit {result.returncode} "
                                 f"for {args!r}\n{result.stdout!r}\n{result.stderr!r}")
            return result.stdout

        report = json.loads(run(cli, "check", path, "--json", status=0 if accepted else 1))
        if not accepted:
            if (report["ok"] is not False or report["code"] != case["code"]
                    or report["line"] != case["line"]):
                raise SystemExit(f"{case['name']}: wrong rejection {report}")
            return
        if report["ok"] is not True:
            raise SystemExit(f"{case['name']}: unexpected rejection {report}")

        for target in ([], ["--target", "wasm32-wasip1"]):
            label = target[-1] if target else "native"
            if target:
                run(cli, "build", path, *target, "-o", "main.wasm")
                program = ["node", "--no-warnings", HERE / "wasi.mjs", "main.wasm"]
            else:
                program = [cli, "run", path, "--"]
            output = run(*program, *case.get("args", []))
            if output != case["stdout"].encode("utf-8"):
                raise SystemExit(f"{case['name']} ({label}): unexpected output {output!r}")
            count = case["tests"]
            result = json.loads(run(cli, "test", path, *target, "--json", status=0 if count else 1))
            if count:
                matches = result["ok"] is True and result["tests"] == count and result["failures"] == []
            else:
                matches = result["ok"] is False and result["code"] == "no_tests"
            if not matches:
                raise SystemExit(f"{case['name']} ({label}): unexpected tests {result}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", type=Path, default=Path("target/release/blasto"))
    cli = parser.parse_args().blasto.resolve()
    suite = json.loads(BASELINE.read_text(encoding="utf-8"))
    if suite["schema"] != "blasto.syntax.v1" or not suite["accept"] or not suite["reject"]:
        raise SystemExit("Expected a nonempty syntax v1 baseline")
    seen = set()
    for group in ("accept", "reject"):
        for case in suite[group]:
            if case["name"] in seen:
                raise SystemExit(f"Duplicate syntax case {case['name']}")
            seen.add(case["name"])
            check_case(cli, case, group == "accept")
    print(f"Syntax v1 passed for {len(suite['accept'])} programs on native and WASI "
          f"and {len(suite['reject'])} expected rejections.")


if __name__ == "__main__":
    main()
