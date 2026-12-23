"""Check both directions together with python3 -I spec/job_154.py.

Add --native to compare the same reports with .scratch/target/debug/blasto.
This example uses uppercase Roman numerals for 1 through 3999. Spec v3 uses
integers, so a spelling ID indexes SPELLINGS and a rejection is a missing result.
"""

import argparse
import json
import subprocess
from copy import deepcopy
from pathlib import Path
from tempfile import TemporaryDirectory


HERE = Path(__file__).resolve().parent
SCRATCH = HERE.parent / ".scratch"
TOKENS = (
    (1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"),
    (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"),
    (5, "V"), (4, "IV"), (1, "I"),
)
VALUES = {symbol: value for value, symbol in TOKENS if len(symbol) == 1}


def to_roman(number):
    if type(number) is not int or not 1 <= number <= 3999:
        raise ValueError("Expected an integer from 1 through 3999")
    result = ""
    for value, token in TOKENS:
        count, number = divmod(number, value)
        result += token * count
    return result


def from_roman(text):
    # The longest canonical spelling in this range is 3888 (MMMDCCCLXXXVIII).
    if not isinstance(text, str) or not 1 <= len(text) <= 15:
        raise ValueError("Expected a Roman numeral")
    total = previous = 0
    for symbol in reversed(text):
        if symbol not in VALUES:
            raise ValueError("Unknown Roman symbol")
        value = VALUES[symbol]
        total += -value if value < previous else value
        previous = value
    # An additive spelling like IIII has a value, but only IV is canonical.
    if to_roman(total) != text:
        raise ValueError("Non-canonical Roman numeral")
    return total


# Fixed examples are independent of both conversion functions.
PAIRS = {1: "I", 4: "IV", 9: "IX", 40: "XL", 58: "LVIII", 90: "XC",
         400: "CD", 900: "CM", 1994: "MCMXCIV", 3888: "MMMDCCCLXXXVIII", 3999: "MMMCMXCIX"}
REJECT = {"four-ones": "IIII", "bad-pair": "IL", "repeated": "IIV", "too-large": "MMMM",
          "lowercase": "iv", "space": " IV", "empty": ""}
SPELLINGS = (*PAIRS.values(), *REJECT.values())
MISSING = {"missing": True}


def fixtures():
    numbers = {"min": 0, "max": 4000, "unit": "integer"}
    spellings = {"min": 0, "max": len(SPELLINGS) - 1, "unit": "spelling-id"}
    encode, decode = [], []
    for number, text in PAIRS.items():
        code = SPELLINGS.index(text)
        encode.append((f"number-{number}", number, code, f"Write {number} as {text}."))
        decode.append((f"spelling-{code}", code, number, f"Read {text} as {number}."))
    for number in (0, 4000):
        encode.append((f"outside-{number}", number, MISSING, f"Reject {number}."))
    for name, text in REJECT.items():
        decode.append((name, SPELLINGS.index(text), MISSING, f"Reject {text!r} under the strict rule."))
    return (
        direction("encode", "number", numbers, spellings, encode),
        direction("decode", "spelling", spellings, numbers, decode),
    )


def measure(name, value):
    try:
        if name == "decode":
            return from_roman(SPELLINGS[value])
        text = to_roman(value)
    except ValueError:
        return MISSING
    # An unexpected spelling outside the fixture must fail the run.
    return SPELLINGS.index(text)


def direction(name, argument, inputs, output, rows):
    header = {"version": 3, "operation": f"roman.{name}", "revision": 1,
              "inputs": {argument: inputs}, "output": {**output, "allowMissing": True}}
    examples, results = [], []
    for case, value, expected, rule in rows:
        call = {"id": case, "inputs": {argument: value}}
        examples.append({**call, "rule": rule, "expected": expected})
        results.append({**call, "actual": measure(name, value)})
    return (dict(header, purpose=f"Strict Roman numeral conversion ({name}).", examples=examples),
            dict(header, target="python", results=results))


def replay(work, checkers):
    def save(name, data):
        path = work / f"{name}.json"
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    (encode, encoded), (decode, decoded) = fixtures()
    first, second = save("encode", encode), save("decode", decode)
    forward, reverse = save("encoded", encoded), save("decoded", decoded)

    def check(left, right, code, state, failures):
        args = [first, "--results", left, "--target", "python", "--also",
                second, "--results", right, "--target", "python"]
        reference = None
        for command in checkers:
            result = subprocess.run([*command, *args], capture_output=True, timeout=5)
            if result.returncode != code or result.stderr:
                raise AssertionError(f"Expected exit {code}, got {result}")
            reply = json.loads(result.stdout)
            if reference is not None and reply != reference:
                raise AssertionError(f"Native and reference differ: {reply} vs {reference}")
            reference = reply
            if reply["state"] != state or [item["failed"] for item in reply["checks"]] != failures:
                raise AssertionError(reply)
        return reference["checks"]

    good = check(forward, reverse, 0, "examples-match", [[], []])
    for item, spec in zip(good, (encode, decode)):
        if item["passed"] != [row["id"] for row in spec["examples"]]:
            raise AssertionError(item)

    def mistake(report, case, answer):
        copy = deepcopy(report)
        next(row for row in copy["results"] if row["id"] == case)["actual"] = answer
        return save(f"wrong-{case}", copy)

    additive = mistake(encoded, "number-4", SPELLINGS.index("IIII"))
    permissive = mistake(decoded, "four-ones", 4)
    check(additive, reverse, 4, "mismatch", [["number-4"], []])
    check(forward, permissive, 4, "mismatch", [[], ["four-ones"]])
    # 4 → IIII → 4 would round-trip even though both directions are wrong.
    check(additive, permissive, 4, "mismatch", [["number-4"], ["four-ones"]])
    malformed = mistake(decoded, "empty", {"missing": 1})
    invalid = check(additive, malformed, 1, "invalid", [["number-4"], []])
    if invalid[1]["skipped"] != good[1]["passed"] or invalid[1]["passed"]:
        raise AssertionError(invalid)
    print(f"{len(good[0]['passed'])} encode and {len(good[1]['passed'])} decode examples matched. "
          "Both 4 → IIII and IIII → 4 failed as required. Malformed report rejected.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", action="store_true")
    options = parser.parse_args()
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    commands = [[*node, HERE / "check.mjs"]]
    if options.native:
        binary = SCRATCH / "target/debug/blasto"
        if not binary.is_file():
            parser.error(f"Missing native checker at {binary}")
        commands.append([binary, "spec", "check"])
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="roman-") as folder:
        replay(Path(folder), commands)
