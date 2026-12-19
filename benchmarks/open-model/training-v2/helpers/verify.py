"""Check only the reviewed helper writing examples, offline."""
import argparse
import json
from pathlib import Path
import re
from runpy import run_path
import subprocess
from tempfile import TemporaryDirectory


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
FILES = ("decisions.json", "namespaces.json", "pure.json", "text.json")


def check_helpers(cli, row, folder):
    source = folder / "input.blasto"
    source.write_text(row["source"], encoding="utf-8")

    def run(*args):
        return subprocess.run([cli, *args], check=True, cwd=folder, stdin=subprocess.DEVNULL,
                              stdout=subprocess.PIPE, timeout=60).stdout

    run("check", source)
    functions = json.loads(run("doc", source, "--json"))["functions"]
    helpers = [fn for fn in functions if fn["name"] != "main"]
    if not helpers:
        raise ValueError("missing helper")
    for fn in helpers:
        name = fn["name"]
        if not fn["pure"] or not re.search(r"(?<![\w.])" + re.escape(name) + r"(?!\w|\.\w)", row["task"]):
            raise ValueError(f"expected a !pure helper named in the request, got {name}")
        affected = json.loads(run("doc", source, "--affected", name, "--json"))
        if "main" not in affected["direct_callers"]:
            raise ValueError(f"main must call {name} directly")
    return len(helpers)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", type=Path, default=ROOT / "target/release/blasto")
    cli = parser.parse_args().blasto.resolve()
    # Load the common native and WASI checks without running the full suite.
    tools = run_path(str(HERE.parents[1] / "verify_data.py"))
    ids, sources = set(), set()
    helpers = cases = 0
    for filename in FILES:
        rows = tools["rows"](HERE / filename)
        if len(rows) != 12:
            raise SystemExit(f"{filename} needs 12 programs")
        for row in rows:
            name, source = row["id"], row["source"].strip()
            if not name or name in ids or not source or source in sources:
                raise SystemExit(f"{filename}/{name} has a missing or duplicate ID or source")
            ids.add(name)
            sources.add(source)
            if row["kind"] != "write" or not row["task"].strip():
                raise SystemExit(f"{name} needs a writing request")
            if len(row["cases"]) != 3 or len({tuple(args) for args, _ in row["cases"]}) != 3:
                raise SystemExit(f"{name} needs three distinct inputs")
            try:
                with TemporaryDirectory() as folder:
                    helpers += check_helpers(cli, row, Path(folder))
                    cases += tools["verify"](cli, row, Path(folder))
            except (OSError, subprocess.SubprocessError, ValueError) as error:
                raise SystemExit(f"{filename}/{name}: {error}") from error
    if helpers != 56:
        raise SystemExit(f"Expected 56 helpers, found {helpers}")
    print(f"{len(ids)} programs and {helpers} helpers passed: {cases} native cases and {cases} WASI cases")


if __name__ == "__main__":
    main()
