"""Compare reviewed PHP examples with imported Blasto on native and WASI."""

import argparse
import json
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
MIGRATION = ROOT / "examples/migration"
sys.path.insert(0, str(MIGRATION))
from compare import PHP_IMAGE

# Only these trusted fixtures and the calls below go to PHP. Rejection
# fixtures and importer output are never passed to the PHP interpreter.
TICKETS = (MIGRATION / "tickets.php").read_text(encoding="utf-8")
TICKET_CASES = [
    ("seats(3, 1)", 4),
    ("seats(4294967296, 2)", 4294967298),
    ("admission(3, 1, 4)", "Welcome"),
    ("admission(3, 1, 3)", "Waitlist"),
    ("admission(0, 0, 0)", "Welcome"),
]

BUDGET = """<?php
declare(strict_types=1);

function invitation(int $cost, int $people, int $limit): string {
    if (affordable($cost, $people, $limit)) {
        return "Yes";
    } else {
        return "No";
    }
}

function affordable(int $cost, int $people, int $limit): bool {
    if ($people <= 0) {
        return false;
    } else {
        return share($cost, $people) <= $limit;
    }
}

function share(int $cost, int $people): int {
    return intdiv($cost, $people);
}

function balance(int $cash, int $price, int $count): int {
    $left = $cash - $price * $count;
    return $left;
}

function ticketId(int $offset): int {
    $next = 2147483647 + 1;
    $next = $next + $offset;
    return $next;
}

function badge(bool $member, string $name): string {
    return $member ? $name : 'Guest';
}

function qualifies(int $cost, int $count, bool $free): bool {
    return $free || ($count !== 0 && intdiv($cost, $count) <= 10);
}

function named(string $name): bool {
    return !($name === 'Guest');
}
"""
BUDGET_CASES = [
    ("invitation(20, 2, 10)", "Yes"),
    ("invitation(20, 2, 9)", "No"),
    ("invitation(20, 0, 9)", "No"),  # The other branch would divide by zero.
    ("affordable(30, 3, 10)", True),
    ("affordable(30, 3, 9)", False),
    ("affordable(30, -1, 10)", False),
    ("share(17, 5)", 3),
    ("share(-17, 5)", -3),
    ("share(17, -5)", -3),
    ("share(9223372036854775807, 2)", 4611686018427387903),
    ("balance(3, 5, 4)", -17),
    ("balance(4294967301, 1, 1)", 4294967300),
    ("ticketId(5)", 2147483653),
    ('badge(true, "Zoë")', "Zoë"),
    ('badge(false, "Alex")', "Guest"),
    ('named("Guest")', False),
    ('named("Zoë")', True),
    ("qualifies(30, 0, true)", True),
    ("qualifies(30, 0, false)", False),
    ("qualifies(30, 3, false)", True),
    ("qualifies(33, 3, false)", False),
]

BUILTINS = """<?php
declare(strict_types=1);

function jsonNumber(int $n): string { return json_encode($n); }
function jsonPair(int $n): string { return json_encode([$n, $n + 1]); }
function jsonWords(string $name): string { return json_encode(['A', $name]); }
function leftOver(int $n): int { return $n % 3; }
function jsonFlag(bool $flag): string { return json_encode($flag); }
function jsonText(string $s): string { return json_encode($s); }
function bytesIn(string $s): int { return strlen($s); }
function lowerCaseText(string $s): string { return strtolower($s); }
function upperCaseText(string $s): string { return strtoupper($s); }
function tidy(string $s): string { return trim($s); }
function containsText(string $s, string $part): bool { return str_contains($s, $part); }
function begins(string $s, string $part): bool { return str_starts_with($s, $part); }
function ends(string $s, string $part): bool { return str_ends_with($s, $part); }
function renameItem(string $label, string $old, string $new): string {
    return str_replace($old, $new, $label);
}
function stars(int $count): string { return str_repeat('★', $count); }
function markSold(string $label): string { return str_replace('Open', 'Sold', trim($label)); }
function stamp(string $name, string $city): string {
    $label = trim($name) . ' / ' . strtoupper($city);
    return json_encode($label);
}
function magnitude(int $x): int { return abs($x); }
function smaller(int $x, int $y): int { return min($x, $y); }
function larger(int $x, int $y): int { return max($x, $y); }
function capped(int $x, int $limit): int { return min(abs($x), max(0, $limit)); }
"""
BUILTIN_CASES = [
    ("jsonNumber(9223372036854775807)", "9223372036854775807"),
    ("jsonNumber(-12)", "-12"),
    ("jsonPair(3)", "[3,4]"),
    ('jsonWords("B")', '["A","B"]'),
    ("leftOver(-7)", -1),
    ("jsonFlag(true)", "true"),
    ("jsonFlag(false)", "false"),
    ('jsonText("")', '""'),
    # PHP's default JSON format escapes slashes and uses UTF-16 surrogate
    # pairs for emoji. Compare the encoded text itself, including the quotes.
    (r'jsonText("A/B \"Zoë\" 😀 \t\r\n\\")', r'"A\/B \"Zo\u00eb\" \ud83d\ude00 \t\r\n\\"'),
    ('jsonText("\x00\x01\b\f")', r'"\u0000\u0001\b\f"'),
    ('bytesIn("Zoë 😀")', 9),
    ('lowerCaseText("ÉCOLE")', "École"),
    ('upperCaseText("straße")', "STRAßE"),
    (r'tidy("\t hello \r\n")', "hello"),
    ('tidy("\x00\x0broom\x0b\x00")', "room"),
    ('tidy("\u00a0a\u00a0")', "\u00a0a\u00a0"),
    ('containsText("café", "fé")', True),
    ('containsText("café", "FÉ")', False),
    ('containsText("café", "")', True),
    ('begins("Menu", "Me")', True),
    ('begins("Menu", "nu")', False),
    ('ends("Group 😀", "😀")', True),
    ('ends("Group 😀", "Group")', False),
    ('renameItem("Tea and Tea", "Tea", "Coffee")', "Coffee and Coffee"),
    ('renameItem("Coffee", "", "Tea")', "Coffee"),
    ('renameItem("café", "é", "e")', "cafe"),
    ('renameItem("Box", "x", "")', "Bo"),
    ('renameItem("aaa", "aa", "b")', "ba"),
    ('stars(3)', "★★★"),
    ('stars(0)', ""),
    ('markSold(" Open ")', "Sold"),
    ('stamp(" Ana ", "ny")', r'"Ana \/ NY"'),
    ("magnitude(-9223372036854775807)", 9223372036854775807),
    ("smaller(4294967296, -3)", -3),
    ("larger(-1, 4294967296)", 4294967296),
    ("capped(-20, 5)", 5),
    ("capped(-20, -5)", 0),
]

# Each fixture exercises a distinct unsupported or ambiguous construct.
REJECT = {
    "top-level output": "function f(): int { return 1; } echo 2;",
    "top-level call": "function f(): int { return 1; } f();",
    "loose equality": "function f(int $x): bool { return $x == 1; }",
    "truthy integer": "function f(int $x): int { return $x ? 1 : 0; }",
    "integer too large": "function f(): int { return 9223372036854775808; }",
    "float": "function f(float $x): float { return $x; }",
    "division": "function f(int $x): int { return $x / 2; }",
    "untyped input": "function f($x): int { return $x; }",
    "default input": "function f(int $x = 1): int { return $x; }",
    "by reference": "function f(int &$x): int { return $x; }",
    "unknown call": "function f(int $x): int { return unknown($x); }",
    "dynamic call": "function f(string $name): int { return $name(); }",
    "array": "function f(int $x): int { return [$x][0]; }",
    "interpolation": 'function f(string $x): string { return "Hello $x"; }',
    "missing branch": "function f(bool $x): int { if ($x) { return 1; } }",
    "invalid syntax": "function f(int $x): int { return $x + ; }",
    "duplicate name": "function f(): int {return 1;} function f(): int {return 2;}",
    "cycle": "function f(): int {return g();} function g(): int {return f();}",
    "type change": "function f(int $x): int { $x = false; return 0; }",
    "wrong call": "function f(): int { return intdiv(1, true); }",
    "JSON flags": "function f(string $a): string { return json_encode($a, 1); }",
    "JSON object": "function f(int $x): string { return json_encode(['price' => $x]); }",
    "mixed items": "function f(int $x): string { return json_encode([$x, true]); }",
    "empty list": "function f(): string { return json_encode([]); }",
    "string coercion": "function f(int $n): string { return 'number ' . $n; }",
    "nested coercion": "function f(bool $x): string { return json_encode(strlen($x)); }",
    "custom trim": "function f(string $s): string { return trim($s, 'x'); }",
    "replacement array": "function f(string $s): string { return str_replace(['a'], 'b', $s); }",
    "replacement count": "function f(string $s): string { return str_replace('a', 'b', $s, $n); }",
    "replacement coercion": "function f(string $s): string { return str_replace('a', 1, $s); }",
    "replacement order": "function f(string $s): string { return str_replace(trim($s), 'b', trim($s)); }",
    "repeat coercion": "function f(string $s): string { return str_repeat($s, '2'); }",
    "numeric coercion": "function f(string $s): int { return abs($s); }",
    "mixed comparison": "function f(int $a): int { return max($a, '1'); }",
    "extra argument": "function f(int $a): int { return min(1, 2, $a); }",
}


def reference(php, source, cases):
    # A fixed driver runs through stdin. No mounted files, network or input paths.
    driver = source + "\nif (PHP_INT_SIZE !== 8) { exit(64); }\n"
    driver += "".join(f"echo json_encode({call}, JSON_THROW_ON_ERROR), PHP_EOL;\n"
                      for call, _ in cases)
    result = subprocess.run(php, input=driver, encoding="utf-8", stdout=subprocess.PIPE,
                            timeout=30)
    if result.returncode == 64:
        raise SystemExit("Use 64-bit PHP for the i64 comparison")
    result.check_returncode()
    checks = []
    for (call, expected), line in zip(cases, result.stdout.splitlines(), strict=True):
        value = json.loads(line)
        if type(value) is not type(expected) or value != expected:
            raise SystemExit(f"PHP {call} returned {value!r}, expected {expected!r}")
        checks.append(f"test({call} === {json.dumps(value, ensure_ascii=False)});")
    return checks


def convert(cli, folder, source, function=None, reject=None):
    path = folder / "input.php"
    path.write_bytes(source.encode())
    cmd = [cli, "import", "php", path]
    if function:
        cmd.extend(["--function", function])
    result = subprocess.run([*cmd, "--json"], capture_output=True, timeout=30)
    if path.read_bytes() != source.encode():
        raise SystemExit("The importer modified its input")
    data = json.loads(result.stdout)
    if reject:
        if (result.returncode != 1 or data.get("ok") is not False or "source" in data or
                data.get("code") != "import"):
            raise SystemExit(f"Expected rejection for {reject}: {data}")
        return
    if (result.returncode != 0 or data.get("ok") is not True or
            data.get("schema") != "blasto.import.v1" or data.get("language") != "php" or
            not data["source"].rstrip().endswith("function main(): void {}")):
        raise SystemExit(f"Failed to import {function or 'whole file'}: {data}")
    return data["source"]


def compare(cli, folder, source, checks, helpers, selected=None):
    converted = convert(cli, folder, source, selected)
    program = folder / "converted.blasto"
    program.write_text(converted + "\n" + "\n".join(checks) + "\n", encoding="utf-8")
    docs = json.loads(subprocess.check_output([cli, "doc", program, "--json"], timeout=30))
    names = {fn["name"] for fn in docs["functions"]}
    if names != helpers | {"main"}:
        raise SystemExit(f"Wrong functions for {selected or 'whole file'}: {sorted(names)}")
    for target in ([], ["--target", "wasm32-wasip1"]):
        result = subprocess.run([cli, "test", program, "--release", "--json", *target],
                                stdout=subprocess.PIPE, timeout=60)
        report = json.loads(result.stdout)
        if result.returncode or not report["ok"] or report["tests"] != len(checks) or report["failures"]:
            raise SystemExit(f"Unexpected test report: {report}")
    print(f"{selected or 'Whole file'} matched PHP for {len(checks)} cases on native and WASI")


def check_selection(cli, folder, tickets):
    # Never execute this mixed file in PHP. An unsupported expression blocks
    # its callers, while independent functions can still be selected.
    mixed = TICKETS + """
function half(int $n): int { return $n / 2; }
function part(int $n): int { return half($n); }
"""
    path = folder / "mixed.php"
    path.write_text(mixed, encoding="utf-8")
    report = json.loads(subprocess.check_output(
        [cli, "import", "php", path, "--list", "--json"], timeout=30))
    statuses = {item["name"]: item["status"] for item in report["functions"]}
    if (report.get("schema") != "blasto.import.list.v1" or "source" in report or
            statuses != {"seats": "candidate", "admission": "candidate",
                         "half": "blocked", "part": "blocked"}):
        raise SystemExit(f"Wrong import inventory: {report}")
    convert(cli, folder, mixed, reject="mixed file")
    convert(cli, folder, mixed, "part", reject="unsupported dependency")
    compare(cli, folder, mixed, tickets, {"seats", "admission"}, "admission")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", default="blasto", help="path to the compiler")
    parser.add_argument("--docker-php", action="store_true", help="use the cached pinned PHP image")
    args = parser.parse_args()
    php = ["php", "-n"]
    if args.docker_php:
        php = ["docker", "run", "--rm", "-i", "--pull=never", "--network", "none",
               "--read-only", "--cap-drop", "ALL", "--user", "65532:65532", PHP_IMAGE, *php]
    tickets = reference(php, TICKETS, TICKET_CASES)
    budget = reference(php, BUDGET, BUDGET_CASES)
    builtins = reference(php, BUILTINS, BUILTIN_CASES)
    with tempfile.TemporaryDirectory() as temp:
        folder = Path(temp)
        cli = args.blasto
        compare(cli, folder, TICKETS, tickets, {"seats", "admission"})
        compare(cli, folder, TICKETS, tickets[:2], {"seats"}, "seats")
        chain = {"invitation", "affordable", "share"}
        extras = {"balance", "ticketId", "badge", "qualifies", "named"}
        compare(cli, folder, BUDGET, budget, chain | extras)
        compare(cli, folder, BUDGET, budget[:3], chain, "invitation")
        helpers = {call.split("(", 1)[0] for call, _ in BUILTIN_CASES}
        compare(cli, folder, BUILTINS, builtins, helpers)
        check_selection(cli, folder, tickets)
        convert(cli, folder, TICKETS, "Admission", reject="case mismatch")
        for label, snippet in REJECT.items():
            convert(cli, folder, "<?php\n" + snippet + "\n", reject=label)
        print(f"Rejected {len(REJECT) + 1} unsupported imports without executing them")


if __name__ == "__main__":
    main()
