"""Check imported and hand-translated pricing rules against PHP and an independent rounding formula."""

import argparse
import json
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
PHP_IMAGE = "php:8.4-cli-alpine@sha256:956b490b27ee583db3b5dc85b23dcec5103e03a87bdc32504350490349489f02"


def compare(label, output, cases):
    lines = output.splitlines()
    if len(lines) != len(cases):
        raise SystemExit(f"{label} returned {len(lines)} results for {len(cases)} inputs")
    for (cents, pct), value in zip(cases, lines):
        # Round the discount up, which rounds the remaining amount down.
        expected = cents - (cents * pct + 99) // 100
        if value != str(expected):
            raise SystemExit(f"{label} returned {value} for {cents}, {pct} (expected {expected})")
    print(f"{label} passed {len(cases)} cases")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--docker-php", action="store_true", help="use the pinned PHP image")
    parser.add_argument("--blasto", default="blasto", help="path to the Blasto compiler")
    args = parser.parse_args()
    cases = [(amount, pct) for amount in (0, 1, 99, 100, 101, 2**32 - 1) for pct in range(101)]
    php = ROOT / "examples/migration/discount.php"
    cmd = ["php", str(php)]
    if args.docker_php:
        cmd = ["docker", "run", "--rm", "-i", "--network", "none", "--read-only",
               "--cap-drop", "ALL", "--user", "65532:65532", "-v", f"{php}:/reference.php:ro",
               PHP_IMAGE, "php", "/reference.php"]
    compare("PHP", subprocess.check_output(cmd, input=json.dumps(cases), text=True), cases)

    typed = ROOT / "examples/migration/typed.php"
    definition = "function due" + typed.read_text().split("function due", 1)[1].rstrip()
    if definition not in php.read_text():
        raise SystemExit("The import fixture no longer matches the PHP reference")
    imported = json.loads(subprocess.check_output(
        [args.blasto, "import", "php", str(typed), "--json"], text=True))
    if imported.get("schema") != "blasto.import.v1" or not imported.get("ok"):
        raise SystemExit("Unexpected PHP import result")

    # Exercise both the automatic signed translation and the unsigned reference.
    # Batch the calls in one program so process startup does not dominate this check.
    calls = "".join(f"    console.log(due({amount},{pct}));\n" for amount, pct in cases)
    with tempfile.TemporaryDirectory() as temp:
        path = Path(temp) / "prices.blasto"
        for label, sample in [
            ("Imported", imported["source"]),
            ("Handwritten", (ROOT / "examples/discount.blasto").read_text()),
        ]:
            functions, entry, _ = sample.partition("function main(): void")
            if not entry:
                raise SystemExit(f"Expected a main function in {label} code")
            path.write_text(functions + "function main(): void {\n" + calls + "}\n")
            compare(label + " native", subprocess.check_output(
                [args.blasto, "run", str(path), "--release"], text=True), cases)
            wasm = path.with_suffix(".wasm")
            subprocess.run([args.blasto, "build", str(path), "--release", "--target",
                            "wasm32-wasip1", "-o", str(wasm)], check=True)
            compare(label + " WASI", subprocess.check_output(
                ["node", str(ROOT / "tests/wasi.mjs"), str(wasm)], text=True), cases)


if __name__ == "__main__":
    main()
