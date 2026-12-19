"""Compiler checks only. These probes never enter a model request or score."""

import argparse
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
from isolate import sandbox


def programs():
    # Use a placeholder only at known list connectors. Leave template tags,
    # ranges, comments, identifiers and strings byte-identical.
    examples = ROOT / "examples"
    prices = (examples / "prices.blasto").read_text()
    if prices.count("for price in prices") != 1:
        raise ValueError("Unexpected prices fixture")
    yield "helper", prices.replace("for price in prices", "for price @ prices"), "9\n"
    yield "inclusive", (examples / "seat-numbers.blasto").read_text(), "1\n2\n3\n"
    yield "template", (examples / "shops.blasto").read_text(), (
        "<ul>\n  <li>Tea &amp; Cake</li>\n  <li>Book Nook</li>\n</ul>\n"
    )
    suite = json.loads((ROOT / "verification/syntax/v1.json").read_text())
    first = next(case for case in suite["accept"] if case["name"] == "first-two")
    yield first["name"], "\n".join(first["source"]) + "\n", first["stdout"]

    yield "values", """fn main() {
    let of = [9, 2, 9, 7];
    // for n in of and for n of of
    for n @ // ..= inside a comment
        of { print(n) }
    print("for n in of / for n of of")
}
""", "9\n2\n9\n7\nfor n in of / for n of of\n"
    yield "literal", """fn main() {
    for n @ [5, 2, 8, 1] {
        if n == 2 { continue; }
        if n == 8 { break; }
        print(n)
    }
}
""", "5\n"
    yield "nearest-loop", """fn main() {
    for i in 1..3 {
        for of @ if true { ["A", "skip", "B", "stop", "C"] } else { ["D", "E", "F", "G", "H"] } {
            if of == "skip" { continue; }
            if of == "stop" { break; }
            print(i, of)
        }
    }
}
""", "1A\n1B\n2A\n2B\n"
    yield "growable", """fn main() {
    let mut src: [u32] = [];
    let mut dst: [u32] = [];
    for x @ src { print(x) }
    src.push(8);
    for x @ src { dst.push(x); }
    src.set(0, 3);
    print(dst[0], src[0])
}
""", "83\n"


def invalid():
    for kind, body in [
        ("range", "for n of 2..5 {}"),
        ("inclusive", "for n of 2..=5 {}"),
        ("prefix", "let items = [7]; for n ofitems {}"),
        ("missing", "for n [7] {}"),
        ("mixed", "for x in [7] { for y of [8] {} }"),
        ("template", 'let xs = ["a"]; print(html.template("{% for x of xs %}{{ x }}{% endfor %}"))'),
        ("break", "if true { break; }"),
        ("continue", "while false {} continue;"),
    ]:
        yield kind, "fn main() { " + body + " }", "parse"
    for operation in (
        "x = 4;", "src.push(x);", "src.set(0, x);", "src.remove(0);",
        "if try src.push(x) {} else {}",
    ):
        yield operation, """fn main() {
    let mut src: [u32] = [];
    src.push(8);
    for x @ src { """ + operation + " }\n}\n", "compile"


def check(cli, source, error=None, output=None):
    with sandbox(cli, source) as run:
        def command(*args, status=0):
            result = run(*args)
            if result.returncode != status:
                raise RuntimeError(f"{cli} {args}: {result}\n{source}")
            return result.stdout

        report = json.loads(command("blasto", "check", "main.blasto", "--json",
                                    status=1 if error else 0))
        if report["ok"] is not (error is None) or report.get("code") != error:
            raise ValueError(f"{cli}: {report}\n{source}")
        if error:
            return report

        command("blasto", "build", "main.blasto", "-o", "program")
        command("blasto", "build", "main.blasto", "--target", "wasm32-wasip1",
                "-o", "program.wasm")
        native = command("./program")
        wasi = command("node", "--no-warnings", "wasi.mjs", "program.wasm")
        if native != output.encode() or wasi != native:
            raise ValueError(f"{cli}: {native=!r} {wasi=!r} {output=!r}\n{source}")
        if "test total(" in source:
            for flags in ([], ["--target", "wasm32-wasip1"]):
                tests = json.loads(command("blasto", "test", "main.blasto", "--json", *flags))
                if not tests["ok"] or tests["tests"] != 2 or tests["failures"]:
                    raise ValueError(f"{cli}: {tests}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stock", type=Path)
    parser.add_argument("experimental", type=Path)
    args = parser.parse_args()
    variants = [(args.stock.resolve(), "in", "of"), (args.experimental.resolve(), "of", "in")]
    passed = {"native_and_wasi": [], "opposite_rejected": [], "invalid_rejected": []}
    for name, source, output in programs():
        for cli, word, other in variants:
            check(cli, source.replace("@", word), output=output)
            if "@" in source:
                check(cli, source.replace("@", other), error="parse")
        passed["native_and_wasi"].append(name)
        if "@" in source:
            passed["opposite_rejected"].append(name)
    for name, source, error in invalid():
        reports = [check(cli, source.replace("@", word), error) for cli, word, _ in variants]
        if error == "compile":
            code = "E0384" if name == "x = 4;" else "E0502"
            if (reports[0] != reports[1] or reports[0]["line"] != 4
                    or code not in reports[0]["message"]):
                raise ValueError(f"{name}: {reports}")
        passed["invalid_rejected"].append(name)
    print(json.dumps(passed, indent=2))


if __name__ == "__main__":
    main()
