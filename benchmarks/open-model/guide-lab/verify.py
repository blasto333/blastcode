"""Check and run the four reviewed Blasto guide examples on native and WASI."""

import argparse
import json
from pathlib import Path
import re
import subprocess
import tempfile


HERE = Path(__file__).resolve().parent
WASI_RUNNER = (HERE / "../../../tests/wasi.mjs").resolve()
LOAN_TEST = "test days(2) == 14"


def examples(guide):
    """Read the reviewed Markdown itself so we test exactly what the prompt shows."""
    text = (HERE / f"{guide}.md").read_text(encoding="utf-8")
    intro, *sections = text.split("\n## ")
    if len(sections) != 4 or "```" in intro:
        raise SystemExit(f"{guide}: expected four examples")
    languages = ["blasto", "output"]
    if guide == "typescript":
        languages.insert(0, "typescript")
    programs = []
    for section in sections:
        name = section.splitlines()[0]
        inputs = re.findall(r"^Arguments `(.+)`$", section, re.MULTILINE)
        blocks = re.findall(r"^```(\w+)\n(.*?)^```$", section, re.MULTILINE | re.DOTALL)
        if (len(inputs) != 1 or [lang for lang, _ in blocks] != languages
                or section.count("```") != 2 * len(languages)):
            raise SystemExit(f"{guide}: check arguments and code fences for {name}")
        heading = section.split("\nArguments ", 1)[0]
        programs.append((heading, inputs[0], blocks[-2][1], blocks[-1][1]))
    if len({code for _, _, code, _ in programs}) != 4:
        raise SystemExit(f"{guide}: repeated Blasto program")
    return intro, programs


def verify(cli, heading, inputs, code, output):
    name = heading.splitlines()[0]
    loan = LOAN_TEST in code.splitlines()
    arguments = [str(value) for value in json.loads(inputs)]
    expected = output.encode("utf-8")
    with tempfile.TemporaryDirectory() as folder:
        source = Path(folder) / "main.blasto"
        source.write_bytes(code.encode("utf-8"))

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
            report = run(cli, "test", source, *target, "--json", allow_no_tests=not loan)
            if loan:
                result = json.loads(report)
                if (result.get("ok") is not True or result.get("tests") != 1
                        or result.get("failures") != []):
                    raise SystemExit(f"{name} ({label}): expected one passing loan test")
            artifact = Path(folder) / ("main.wasm" if target else "main")
            run(cli, "build", source, *target, "-o", artifact)
            runner = ["node", "--no-warnings", WASI_RUNNER] if target else []
            actual = run(*runner, artifact, *arguments)
            if actual != expected:
                raise SystemExit(f"{name} ({label}): expected {expected!r}, got {actual!r}")
        print(f"{name} passed on native and WASI")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", type=Path, default=Path("target/release/blasto"))
    cli = parser.parse_args().blasto.resolve()
    intro, programs = examples("direct")
    if (intro, programs) != examples("typescript"):
        raise SystemExit("The guides must match in instructions, goals, arguments, Blasto and output")
    _, _, loan_code, _ = programs[2]
    if LOAN_TEST not in loan_code.splitlines():
        raise SystemExit(f"The loan example must include `{LOAN_TEST}`")
    for example in programs:
        verify(cli, *example)


if __name__ == "__main__":
    main()
