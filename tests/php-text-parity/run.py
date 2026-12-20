"""Compare the reviewed PHP 8 string calls with their native and WASI imports."""

import argparse
import json
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "examples/migration"))
from compare import PHP_IMAGE

# These fixed calls use the same syntax in PHP and Blasto. Keep expected
# values independent of both runtimes. Never accept calls from the command line.
CASES = [
    ('byteCount("")', 0),
    ('byteCount("é")', 2),
    ('byteCount("e\u0301")', 3),
    ('byteCount("Café ☕")', 9),
    ('lowerText("ÉTÉ À PARIS")', "ÉtÉ À paris"),
    ('upperText("café Straße")', "CAFé STRAßE"),
    # PHP trims space, tab, LF, CR, NUL and vertical tab, but not form feed.
    ('tidy(" \\t\\n\\r\x00\x0bA\\t B\x0b\x00\\r\\n\\t ")', "A\t B"),
    (r'tidy(" \r\n\t ")', ""),
    ('tidy(" \u00a0tea\u00a0 ")', "\u00a0tea\u00a0"),
    ('byteCount(tidy(" \fA\f "))', 3),
    ('containsPart("un café noir", "fé")', True),
    ('containsPart("café", "Fé")', False),
    ('containsPart("café", "fe\u0301")', False),
    ('containsPart("fé", "café")', False),
    ('startsWith("été chaud", "été")', True),
    ('startsWith("été", "Été")', False),
    ('startsWith("chaud été", "été")', False),
    ('endsWith("chaud été", "été")', True),
    ('endsWith("été", "étÉ")', False),
    ('endsWith("été chaud", "été")', False),
    ('containsPart("tea", "")', True),
    ('startsWith("tea", "")', True),
    ('endsWith("tea", "")', True),
    ('containsPart("", "")', True),
    ('startsWith("", "")', True),
    ('endsWith("", "")', True),
    ('containsPart("", "a")', False),
    ('startsWith("", "a")', False),
    ('endsWith("", "a")', False),
    ('repeatText("é!", 3)', "é!é!é!"),
    ('repeatText("tea", 0)', ""),
    ('repeatText("", 4)', ""),
    # PHP takes search, replacement, subject. Blasto takes the subject first.
    ('swapText("é", "ee", "été")', "eetee"),
    ('swapText("aa", "aab", "aaaaa")', "aabaaba"),
    ('swapText("", "x", "tea")', "tea"),
    ('swapText("e", "", "green")', "grn"),
    ('swapText("x", "y", "")', ""),
    ('cleanLabel(" old old ")', "new new"),
    ('markLabel(" tea ", "café", " tea + tea ")', " CAFé + CAFé "),
    ('updateLabel(" tea ", "café", " tea + tea ")', "CAFé + CAFé"),
]

# Import only. Moving the computed subject before the computed search could
# change evaluation order. updateLabel above shows the supported alternative.
UNSAFE_ORDER = """<?php
function unsafeOrder(string $before, string $label): string {
    return str_replace(trim($before), 'new', trim($label));
}
"""


def check_php(source, docker):
    command = ["php", "-n"]
    if docker:
        command = ["docker", "run", "--rm", "-i", "--pull=never", "--network", "none",
                   "--read-only", "--cap-drop", "ALL", "--user", "65532:65532",
                   PHP_IMAGE, *command]
    driver = source + """
if (PHP_MAJOR_VERSION !== 8 || !setlocale(LC_CTYPE, 'C')) { exit(64); }
echo json_encode([PHP_VERSION,
""" + ",\n".join(call for call, _ in CASES) + "\n], JSON_THROW_ON_ERROR);\n"
    result = subprocess.run(command, input=driver.encode(), stdout=subprocess.PIPE, timeout=30)
    if result.returncode == 64:
        raise SystemExit("Use PHP 8 with the C locale")
    result.check_returncode()
    version, *answers = json.loads(result.stdout)
    if len(answers) != len(CASES):
        raise SystemExit(f"PHP returned {len(answers)} answers for {len(CASES)} cases")
    for (call, want), got in zip(CASES, answers):
        if type(got) is not type(want) or got != want:
            raise SystemExit(f"PHP {call!r} returned {got!r}, expected {want!r}")
    print(f"PHP {version} passed {len(CASES)} cases", flush=True)


def import_php(cli, path, source):
    path.write_text(source, encoding="utf-8")
    result = subprocess.run([cli, "import", "php", path, "--json"],
                            stdout=subprocess.PIPE, timeout=30)
    return result.returncode, json.loads(result.stdout)


def check_order(cli, folder):
    status, report = import_php(cli, folder / "order.php", UNSAFE_ORDER)
    if (status != 1 or report.get("ok") is not False or
            report.get("code") != "import" or "source" in report or
            "str_replace arguments in local variables" not in report.get("message", "")):
        raise SystemExit(f"Expected an argument order refusal, got {report}")
    print("Importer rejected unsafe str_replace argument order", flush=True)


def compare(cli, folder, source):
    status, report = import_php(cli, folder / "strings.php", source)
    if (status or report.get("ok") is not True or report.get("schema") != "blasto.import.v1" or
            report.get("language") != "php"):
        raise SystemExit(f"Unexpected PHP import result: {report}")
    tests = "".join(f"test({call} === {json.dumps(want, ensure_ascii=False)});\n"
                    for call, want in CASES)
    program = folder / "strings.blasto"
    program.write_text(report["source"] + "\n" + tests, encoding="utf-8")
    subprocess.run([cli, "check", program], check=True, timeout=30)
    for target, flags in [("native", []), ("WASI", ["--target", "wasm32-wasip1"])]:
        result = subprocess.run([cli, "test", program, "--release", "--json", *flags],
                                stdout=subprocess.PIPE, timeout=60)
        report = json.loads(result.stdout)
        if (result.returncode or report.get("ok") is not True or
                report.get("tests") != len(CASES) or report.get("failures") != []):
            raise SystemExit(f"{target} comparison failed: {report}")
        print(f"{target} matched PHP for {len(CASES)} cases")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", default="blasto", help="path to the development CLI")
    parser.add_argument("--docker-php", action="store_true", help="use the cached pinned PHP image")
    args = parser.parse_args()
    source = (HERE / "strings.php").read_text(encoding="utf-8")
    check_php(source, args.docker_php)
    with tempfile.TemporaryDirectory() as temp:
        folder = Path(temp)
        check_order(args.blasto, folder)
        compare(args.blasto, folder, source)


if __name__ == "__main__":
    main()
