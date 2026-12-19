"""Fixed parser controls only. None of these programs enter model prompts or scores."""

import argparse
import json
from pathlib import Path

from isolate import evaluate


# The third column is the exact printed line. Distinct sentinels distinguish
# taking the wrong arm from a grouping or type error.
VALUES = [
    ("if yes { if no { 1 } else { 2 } } else { 3 }", "yes ? no ? 1 : 2 : 3", "2"),
    ("if no { 1 } else { if no { 2 } else { 3 } }", "no ? 1 : no ? 2 : 3", "3"),
    ("if no { 1 } else { if no { 2 } else { 3 } }", "no ? 1 : (no ? 2 : 3)", "3"),
    # Moving these parentheses changes the result even with all bool operands.
    ("if yes { no } else { if yes { yes } else { yes } }", "yes ? no : yes ? yes : yes", "false"),
    ("if if yes { no } else { yes } { yes } else { yes }", "(yes ? no : yes) ? yes : yes", "true"),
    ("if yes || no && !yes { 1 + 2 * 3 } else { 4 }", "yes || no && !yes ? 1 + 2 * 3 : 4", "7"),
    ("if 1 + 2 * 3 == 8 { 4 } else { 5 + 6 }", "1 + 2 * 3 == 8 ? 4 : 5 + 6", "11"),
    ("if yes { 2 } else { 3 } + 4", "(yes ? 2 : 3) + 4", "6"),
    ("if yes { 2 } else { 3 + 4 }", "yes ? 2 : 3 + 4", "2"),
    ("5 * if no { 2 } else { 3 }", "5 * (no ? 2 : 3)", "15"),
    ("!if no { yes } else { no }", "!(no ? yes : no)", "true"),
    ("if no { a } else { b }[0]", "(no ? a : b)[0]", "22"),
    ("if yes { if no { a[1] } else { a[0] } } else { b[1] }",
     "yes ? no ? a[1] : a[0] : b[1]", "11"),
    ('if yes { "if ? : { } else" } else { "x" }', 'yes ? "if ? : { } else" : "x"', "if ? : { } else"),
]

GUARDS = """fn main() {
    // Neither if statements nor guarded reads and updates change spelling.
    let mut items: [str] = [];
    items.push("Tea");
    if false { print("x") } else if true { print("ok") } else { print("y") }
    if try items.remove(1) { print("removed") } else { print("kept") }
    if let first = items[0] { print(first) } else { print("missing") }
    print(if let next = items[1] { next } else { "end" })
}"""


def run(cli, source, cases):
    data = evaluate(cli, source, [args for args, _, _ in cases], reviewed=True)
    if data["check"]["code"] != 0:
        raise AssertionError((source, data["check"]))
    for target in ("native", "wasi"):
        build = data[target]
        if build["code"] != 0 or len(build["runs"]) != len(cases):
            raise AssertionError((source, target, build))
        if source.startswith("test "):
            test = data[f"test_{target}"]
            if test["code"] or json.loads(test["out"])["tests"] != 1:
                raise AssertionError((source, target, test))
        for actual, (args, output, trap) in zip(build["runs"], cases):
            if (actual["out"] != output or (actual["code"] != 0) != bool(trap)
                    or (trap and trap not in actual["err"])):
                raise AssertionError((source, target, args, actual))


def reject(cli, source, reason="parse"):
    check = evaluate(cli, source, reviewed=True)["check"]
    if check["code"] != 1 or json.loads(check["out"])["code"] != reason:
        raise AssertionError((source, reason, check))


def verify(cli, side):
    body = "".join(f"    print({row[side]});\n" for row in VALUES)
    expected = "".join(row[2] + "\n" for row in VALUES)
    # Blasto checks test types during a build. Bare == separates the two sides.
    test = ("test if 1 == 1 { 2 } else { 3 } == 2", "test (1 == 1) ? 2 : 3 == 2")[side]
    source = test + """
fn main() {
    let yes = true;
    let no = false;
    let a = [11];
    let b = [22];
""" + body + "}"
    run(cli, source, [([], expected, "")])
    run(cli, GUARDS, [([], "ok\nkept\nTea\nend\n", "")])

    # One valid index, one trap. Swap the indices to force each selected
    # branch to trap as well as proving the other branch is skipped.
    value = ("if ready { xs[i] } else { xs[j] }", "ready ? xs[i] : xs[j]")[side]
    source = """fn pick(ready: bool, i: u32, j: u32) -> u8 !pure {
    let xs = [37];
    // if ? : else
    VALUE
}
fn main(ready: bool, i: u32, j: u32) { print(pick(ready, i, j)) }""".replace("VALUE", value)
    run(cli, source, [
        (["true", "0", "1"], "37\n", ""),
        (["false", "1", "0"], "37\n", ""),
        (["true", "1", "0"], "", "list index out of bounds"),
        (["false", "0", "1"], "", "list index out of bounds"),
    ])

    choice = ("if true { 1 } else { 2 }", "true ? 1 : 2")
    other = choice[1 - side]
    reject(cli, f"fn main() {{ print({other}) }}")
    reject(cli, f"fn f() -> u8 {{ {other} }} fn main() {{}}")
    reject(cli, f"fn main() {{ {choice[side]} }}")  # never a statement
    for pair in [
        ("if 1 { 2 } else { 3 }", "1 ? 2 : 3"),
        ('if true { 2 } else { "3" }', 'true ? 2 : "3"'),
        ("if false { u8(2) } else { u32(3) }", "false ? u8(2) : u32(3)"),
    ]:
        reject(cli, f"fn main() {{ print({pair[side]}) }}", "compile")
    for pair in [
        ("if true { 1 }", "true ? 1"),
        ("if true { 1 } else { }", "true ? 1 :"),
        ("if true { ?body } else { 2 }", "true ? ?body : 2"),
        ("if true { 1; } else { 2 }", "true ? 1; : 2"),
        ("if true { 1 } else { false ? 2 : 3 }", "true ? 1 : if false { 2 } else { 3 }"),
        ("if true { 1 } else { " * 65 + "2" + " }" * 65, "true ? 1 : " * 65 + "2"),
    ]:
        reject(cli, f"fn main() {{ print({pair[side]}) }}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("alternative", type=Path)
    args = parser.parse_args()
    for index, compiler in enumerate((args.baseline, args.alternative)):
        verify(compiler.resolve(), index)
        print(f"{compiler}: {len(VALUES)} expressions, guards, lazy and trapping arms "
              "on native and WASI, plus syntax and type rejections passed")
