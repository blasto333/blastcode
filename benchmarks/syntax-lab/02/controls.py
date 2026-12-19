"""Check text-call equivalence with trusted controls outside the model exercises."""

import argparse
import json
from pathlib import Path

from dialect import DialectError, TEXT_ARITIES, to_canonical, to_receiver, validate_canonical


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
TARGETS = ("native", "wasi")

# Behavior comes from src/builtins.rs.template, tests/functions.mjs and
# tests/text_edges.blasto. The composition adds a receiver chain and order checks.
OPERATIONS = r'''fn main(name: str) {
    let clean = text.trim(name);
    print("|", clean, "|");
    print(text.upper(clean));
    print(text.lower(clean));
    print(text.contains(clean, "Åé"), " ", text.contains(clean, "ÅÉ"));
    print(text.starts_with(clean, "É"), " ", text.starts_with(clean, "é"));
    print(text.ends_with(clean, "é"), " ", text.ends_with(clean, "É"));
    print(text.bytes(clean), " ", text.chars(clean));
    print(text.slice(clean, 1, 2));
    print(text.replace(clean, "é", "a"));
    print(text.strip_prefix(clean, "É"));
    print(text.strip_suffix(clean, "é"));
    print(text.repeat(text.slice(clean, 1, 2), 2));
    print(text.join([text.trim(" x "), clean, ",", "y"]));
    print(text.lower(text.replace(text.upper(clean), "T", "-")));
    print("|", text.trim("\t A \r"), "|");
    print(text.replace("aaaaa", "aa", "x"));
    print(text.replace("🍵", "", "-"));
    print(text.slice("aé🍵", 1, 2));
    print(text.slice("é", 9223372036854775807, 1))
}
'''

# Adapt the checked split cases from tests/functions.mjs and the plain binding
# from docs/language/syntax.md. Error cases need the existing explicit fallback.
SPLIT = r'''fn parts(input: str, separator: str) -> str !pure {
    if let items: [str] = text.split(input, separator) {
        json.encode(items)
    } else {
        "Invalid list"
    }
}
fn main(input: str, separator: str) {
    let mut labels: [str] = text.split("Sam,Lee,Jo", ",");
    print(text.join(labels));
    print(parts(input, separator));
    let last = parts(text.repeat(",", 1024), ",");
    print(last)
}
'''

# Adapt the declared helper collision from tests/syntax_edits.rs and the
# distinction between a record field and a qualified call in tests/cli.rs.
HELPERS = r'''record Item { trim: str }
fn trim(value: str) -> str !pure { text.join(["helper:", value]) }
fn names.trim(value: str) -> str !pure { trim(value) }
fn main(name: str, names: str) {
    let item = Item(trim: name);
    print(trim(name));
    print(names.trim(name));
    print(text.trim(names));
    print(text.upper(text.trim(item.trim)));
    print(text.trim(names.trim(name)));
    print(text.trim(trim(names)));
    print(math.max(2, 4))
}
'''

LITERALS = '''fn main(name: str) {
    print("name.trim() text.lower(name)"); // text.trim(name) name.upper()
    print("""name.trim() text.trim(name) /* brackets ([{}]) */""");
    print(text.trim(name))
}
'''

AMBIGUOUS = '''fn name.trim() -> str { "Declared helper" }
fn main(name: str) { print(name.trim()) }
'''

COMPLEX = '''fn upper(name: str) -> str !pure { name }
fn main(flag: bool) {
    let names = [" A ", " B "];
    print(text.upper(text.trim(names[1])));
    print(text.trim(if flag { " First " } else { " Last " }));
    print(text.trim(upper(" C ")));
    let text = " D ";
    print(text.trim(text))
}
'''


def rejected(translate, source):
    try:
        translate(source)
    except DialectError:
        return
    raise AssertionError(f"{translate.__name__} accepted {source!r}")


def fixture(name, source, inputs, expected, test_count=0):
    receiver = to_receiver(source)
    if validate_canonical(source) != source or source == receiver:
        raise AssertionError(f"{name} did not distinguish the two surfaces")
    rejected(validate_canonical, receiver)
    rejected(to_canonical, source)
    lowered = to_canonical(receiver)
    if to_receiver(lowered) != receiver:
        raise AssertionError(f"{name} changed after a second round trip")
    return {
        "id": name,
        "namespace": source,
        "receiver": receiver,
        "lowered": lowered,
        "inputs": inputs,
        "expected": expected,
        "test_count": test_count,
    }


def fixtures():
    split_inputs = [["a🍵b🍵", "🍵"], ["a", ""], ["", ","], ["," * 1023, ","], ["," * 1024, ","]]
    split_results = ['["a","b",""]', "Invalid list", '[""]',
                     json.dumps([""] * 1024, separators=(",", ":")), "Invalid list"]
    return [
        fixture("all_scalar_operations", OPERATIONS, [[" \tÉtÅé \n"]], [
            "|ÉtÅé|\nÉTÅé\nÉtÅé\ntrue false\ntrue false\ntrue false\n7 4\ntÅ\n"
            "ÉtÅa\ntÅé\nÉtÅ\ntÅtÅ\nxÉtÅé,y\nÉ-Åé\n| A |\nxxa\n🍵\né🍵\n\n",
        ]),
        fixture("contextual_split_and_list_join", SPLIT, split_inputs,
                [f"SamLeeJo\n{value}\nInvalid list\n" for value in split_results]),
        fixture("strip_prefix_and_suffix", (ROOT / "tests/text_edges.blasto").read_text(),
                [[]], [""], test_count=16),
        fixture("declared_helpers_and_record_fields", HELPERS, [[" a ", " b "]],
                ["helper: a \nhelper: a \nb\nA\nhelper: a\nhelper: b\n4\n"]),
        fixture("opaque_literals_and_comment", LITERALS, [[" Tea "]], [
            "name.trim() text.lower(name)\nname.trim() text.trim(name) /* brackets ([{}]) */\nTea\n",
        ]),
        fixture("compound_receivers", COMPLEX, [["true"], ["false"]], ["B\nFirst\nC\nD\n", "B\nLast\nC\nD\n"]),
    ]


def check_surface():
    for method, arity in TEXT_ARITIES.items():
        args = ", ".join(['"x"'] * arity)
        namespace = f"text.{method}({args})"
        receiver = to_receiver(namespace)
        rejected(to_canonical, namespace)
        rejected(validate_canonical, receiver)
        rejected(validate_canonical, f'text.{method}({args}, "extra")')
        extra = ", ".join(['"extra"'] * arity)
        rejected(to_canonical, f'"x".{method}({extra})')

    mixed = 'fn main(name: str) { print(name.trim(), text.lower(name)) }'
    rejected(validate_canonical, mixed)
    rejected(to_canonical, mixed)
    for translate in (validate_canonical, to_canonical):
        rejected(translate, 'fn text.trim() -> str { "reserved" } fn main() {}')
    rejected(to_canonical, AMBIGUOUS)
    rejected(to_receiver, AMBIGUOUS)
    rejected(to_receiver, 'fn main(name: str) { print(text.trim(// keep\nname)) }')

    # The declaration and both call sites have the same spelling root but
    # argument count distinguishes the qualified helper in this control.
    receiver = to_receiver(HELPERS)
    for snippet in ('fn trim(', 'fn names.trim(', 'print(names.trim(name))',
                    'print((names).trim())', 'item.trim.trim().upper()', 'math.max(2, 4)'):
        if snippet not in receiver:
            raise AssertionError(f"Helper control lost {snippet!r}")
    literal = to_receiver(LITERALS)
    for line in LITERALS.splitlines()[1:3]:
        if line not in literal:
            raise AssertionError(f"Literal or comment changed: {line!r}")
    return 4 * len(TEXT_ARITIES) + 7


def check_frozen_sources():
    manifest = json.loads((HERE / "cases.json").read_text())
    passed = {}
    for skill, field in (("reading", "source"), ("writing", "reference"), ("repair", "source")):
        for case in manifest[skill]:
            namespace = case[field]
            receiver = to_receiver(namespace)
            if to_canonical(receiver) != namespace:
                raise AssertionError(f"Selected source round trip changed {case['id']}")
            rejected(to_canonical, namespace)
            rejected(validate_canonical, receiver)
        passed[skill] = len(manifest[skill])
    return passed


def check_runtime(verify, control):
    for condition, source in (("namespace", control["namespace"]),
                              ("lowered receiver", control["lowered"])):
        result = verify(source, control["inputs"])
        context = f"{control['id']} / {condition}"
        if result["check"]["status"] != 0:
            raise AssertionError(f"{context} check failed: {result['check']}")
        for target in TARGETS:
            report = result[target]
            if report["build"]["status"] != 0:
                raise AssertionError(f"{context} {target} build failed: {report['build']}")
            observed = [(run["status"], run["stdout"]) for run in report["runs"]]
            if observed != [(0, value) for value in control["expected"]]:
                raise AssertionError(f"{context} {target} output differed: {observed!r}")
            if control["test_count"]:
                tests = report["tests"]
                if tests["status"] != 0 or json.loads(tests["stdout"])["tests"] != control["test_count"]:
                    raise AssertionError(f"{context} {target} inline tests failed: {tests}")


def check_compiler_rejections(verify):
    cases = (
        ('fn main(name: str) { print(text.Trim(name)) }', validate_canonical),
        ('fn main(name: str) { print(name.Trim()) }', to_canonical),
        ('fn main(name: str) { print(name.split(",")) }', to_canonical),
        ('fn main(name: str) { let x = name.split(","); print(len(x)) }', to_canonical),
    )
    for source, translate in cases:
        result = verify(translate(source), [["Tea"]])
        if result["check"]["status"] in (0, None):
            raise AssertionError(f"Expected compiler rejection for {source!r}: {result['check']}")
    return len(cases)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--surface-only", action="store_true", help="Check translation without compiling")
    args = parser.parse_args()
    controls = fixtures()
    report = {
        "surface_rejections": check_surface(),
        "frozen_sources_exact_roundtrip": check_frozen_sources(),
        "controls": [{"id": control["id"], "input_pairs": len(control["inputs"]),
                      "inline_test_pairs": control["test_count"]} for control in controls],
        "compiler_rejections": None,
        "targets": [],
    }
    if not args.surface_only:
        from sandbox import verify

        for control in controls:
            check_runtime(verify, control)
        report["compiler_rejections"] = check_compiler_rejections(verify)
        report["targets"] = list(TARGETS)
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
