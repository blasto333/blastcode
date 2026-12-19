"""Check both spellings against trusted source and exact output fixtures."""

import argparse
import os
from pathlib import Path
import subprocess
import tempfile

from spelling import SpellingError, to_alternative, translate


WASI = Path(__file__).resolve().parents[3] / "tests" / "wasi.mjs"

FIXTURES = (
    (
        "seat-loop",
        '''fn main(limit: u32) {
    for n in 1..limit { print("Seat ", n) }
}
''',
        '''fn main(limit: u32) {
    for n in 1..limit { print("Seat {n}") }
}
''',
        ((["1"], b""), (["4"], b"Seat 1\nSeat 2\nSeat 3\n")),
    ),
    (
        "unicode-punctuation-and-unrelated-prints",
        '''fn main(name: str) {
    let n = 4;
    let ready = true;
    print("Réservé «", name);
    print("» — #", n);
    print("Status: ", ready);
    print(name, "?", name);
    print("End.")
}
''',
        '''fn main(name: str) {
    let n = 4;
    let ready = true;
    print("Réservé «{name}");
    print("» — #{n}");
    print("Status: {ready}");
    print(name, "?", name);
    print("End.")
}
''',
        (
            (
                ["Zoë 🌿"],
                "Réservé «Zoë 🌿\n» — #4\nStatus: true\nZoë 🌿?Zoë 🌿\nEnd.\n".encode(),
            ),
            ([""], "Réservé «\n» — #4\nStatus: true\n?\nEnd.\n".encode()),
            ([" {n} "], "Réservé « {n} \n» — #4\nStatus: true\n {n} ? {n} \nEnd.\n".encode()),
        ),
    ),
    (
        "quotes-escapes-and-newlines",
        r'''fn main(label: str) {
    print("Path \"quoted\"\\tail\nnext\r\t|\\", label);
    print(label)
}
''',
        r'''fn main(label: str) {
    print("Path \"quoted\"\\tail\nnext\r\t|\\{label}");
    print(label)
}
''',
        ((['a"b\n'], b'Path "quoted"\\tail\nnext\r\t|\\a"b\n\na"b\n\n'),),
    ),
    (
        "comments-and-unrelated-braces",
        '''fn printable(n: u32) -> u32 !pure { n }
fn main() {
    let text = "print(\\"{n}\\")";
    print(text); // print("ignored {n}")
    let block = """print("{n}")""";
    print(block);
    let n = printable(3);
    print("Seat ", n)
}
'''.replace("\n", "\r\n"),
        '''fn printable(n: u32) -> u32 !pure { n }
fn main() {
    let text = "print(\\"{n}\\")";
    print(text); // print("ignored {n}")
    let block = """print("{n}")""";
    print(block);
    let n = printable(3);
    print("Seat {n}")
}
'''.replace("\n", "\r\n"),
        (([], b'print("{n}")\nprint("{n}")\nSeat 3\n'),),
    ),
)

AMBIGUOUS = (
    'print("{{n}}")',
    'print("{n}")',
    'print("Seat {n")',
    'print("Seat n}")',
    'print("Seat {}")',
    'print("Seat { n }")',
    'print("Seat {n}?")',
    'print("Seat {n}{n}")',
    'print("Seat {n+1}")',
    'print("Seat {n.value}")',
    'print("Seat {n[0]}")',
    'print("Seat {n:03}")',
    'print("Seat {n!r}")',
    'print("Seat {true}")',
    'print("Seat {é}")',
    r'print("Seat \{n}")',
    r'print("Seat {n\}")',
    r'print("Seat \u0020{n}")',
    'print("Seat {n}", n)',
    'print("Seat {n}", n + 1)',
    'print("Seat {n}", n, "!")',
)


def expect_spelling_error(source, condition):
    try:
        translate(source, condition, require_feature=False)
    except SpellingError:
        return
    raise AssertionError(f"{condition} accepted {source!r}")


def check_gates():
    for name, baseline, alternative, _ in FIXTURES:
        assert translate(baseline, "baseline") == baseline, name
        assert translate(alternative, "alternative") == baseline, name
        assert to_alternative(baseline) == alternative, name
        expect_spelling_error(baseline, "alternative")
        expect_spelling_error(alternative, "baseline")

    for call in AMBIGUOUS:
        for condition in ("baseline", "alternative"):
            expect_spelling_error(f"fn main(n: u32) {{ {call} }}", condition)

    # A baseline program can contain comments and line breaks between arguments.
    # Pairing must reject such a location rather than discard them.
    for trivia in (" // keep me\n", "\r\n"):
        source = f'fn main(n: u32) {{ print("Seat ",{trivia} n) }}'
        assert translate(source, "baseline") == source
        try:
            to_alternative(source)
        except SpellingError:
            continue
        raise AssertionError(f"paired without preserving trivia {trivia!r}")


def run(work, *command):
    env = {
        key: os.environ[key]
        for key in ("PATH", "HOME", "RUSTUP_HOME", "CARGO_HOME")
        if key in os.environ
    }
    result = subprocess.run(
        command, cwd=work, env=env, stdin=subprocess.DEVNULL, capture_output=True, timeout=30
    )
    if result.returncode:
        raise AssertionError(f"{command}: exit {result.returncode}\n{result.stderr.decode(errors='replace')}")
    return result.stdout


def check_targets(blasto, node, work):
    for name, baseline, alternative, inputs in FIXTURES:
        for condition, source in (("baseline", baseline), ("alternative", alternative)):
            source_file = work / "main.blasto"
            source_file.write_bytes(translate(source, condition).encode())
            run(work, blasto, "check", source_file)
            native = work / "main"
            wasm = work / "main.wasm"
            run(work, blasto, "build", source_file, "-o", native)
            run(work, blasto, "build", source_file, "--target", "wasm32-wasip1", "-o", wasm)
            targets = (("native", [native]), ("WASI", [node, "--no-warnings", WASI, wasm]))
            for args, expected in inputs:
                for target, command in targets:
                    stdout = run(work, *command, *args)
                    assert stdout == expected, (name, condition, target, args, expected, stdout)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", type=Path, help="run native and WASI fixtures using the pinned CLI")
    parser.add_argument("--node", default="node")
    parser.add_argument("--work-dir", type=Path, default=Path.cwd())
    args = parser.parse_args()
    check_gates()
    print(f"Spelling gates passed for {len(FIXTURES)} pairs and {len(AMBIGUOUS)} rejection cases.")
    if args.blasto:
        with tempfile.TemporaryDirectory(prefix="syntax-01-fixtures-", dir=args.work_dir.resolve()) as work:
            check_targets(args.blasto.resolve(), args.node, Path(work))
        inputs = sum(len(fixture[-1]) for fixture in FIXTURES)
        print(f"Exact output passed for {inputs} trusted input pairs on native Linux and WASI.")


if __name__ == "__main__":
    main()
