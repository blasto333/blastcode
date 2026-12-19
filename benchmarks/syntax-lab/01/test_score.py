"""Unit checks for scoring synthetic records without running a model reply."""

from base64 import b64encode
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from score import paired_summary, program_source, repair_gate, score_program, score_reading


def reply(text, finish="stop"):
    return {
        "text": text,
        "finish": finish,
        "usage": {"prompt_tokens": 10, "completion_tokens": 5},
    }


def target(stdout):
    return {
        "build": {"returncode": 0},
        "cases": [{"returncode": 0, "stdout_b64": b64encode(stdout).decode("ascii")}],
    }


class ScoreTest(unittest.TestCase):
    def test_reading_keeps_exact_bytes_except_one_print_lf(self):
        expected = '"Café", Seat 2'
        for answer in (expected, expected + "\n"):
            self.assertTrue(score_reading(reply(answer), expected)["success"])
        for answer in (
            expected + "\n\n",
            expected + "\r\n",
            expected.replace("é", "e\u0301"),
            expected.replace('"', "'"),
            expected.replace(" ", "\t"),
        ):
            self.assertFalse(score_reading(reply(answer), expected)["success"])
        self.assertFalse(score_reading(reply(expected, "length"), expected)["success"])
        errors = score_reading(reply('"Café", Seat2\n\n'), expected)["output_errors"]
        self.assertEqual(
            errors["reading"], {"observed_outputs": 1, "missing_spaces": 1, "extra_lines": 1}
        )

    def test_fence_retains_actual_content_newlines(self):
        self.assertEqual(program_source("```blasto\ncode\n```"), "code\n")
        self.assertEqual(program_source("```\r\ncode\r\n```\r\n"), "code\r\n")
        original = "```blasto\nline\u2028```"
        self.assertEqual(program_source(original), original)

    def test_repair_preserves_the_whole_protected_suffix(self):
        reference = 'fn main(n: u32) {\n    print("Seat ", n);\n}\n'
        deleted = reference.index(");")
        damaged = reference[:deleted] + reference[deleted + 1 :]
        span = (damaged.index("print"), deleted)
        fixed = repair_gate("```blasto\n" + reference + "```", damaged, reference, span, "baseline")
        self.assertTrue(fixed["protected_code"])
        self.assertTrue(fixed["valid_replacement"])
        self.assertTrue(fixed["source_exact"])
        self.assertFalse(fixed["raw_exact"])
        trimmed = repair_gate(reference[:-1], damaged, reference, span, "baseline")
        self.assertFalse(trimmed["protected_code"])
        mixed = repair_gate(
            reference.replace('print("Seat ", n)', 'print("Seat {n}")'),
            damaged,
            reference,
            span,
            "baseline",
        )
        self.assertTrue(mixed["protected_code"])
        self.assertFalse(mixed["valid_replacement"])

    def test_build_pass_does_not_override_wasi_or_protected_code(self):
        answer = reply("program")
        outputs = ["Seat 2\n"]
        execution = {"native": target(b"Seat 2\n"), "wasi": target(b"Seat2\n\n")}
        row = score_program(answer, outputs, execution, review_ok=True, structure_ok=True)
        self.assertTrue(row["compiled"])
        self.assertFalse(row["success"])
        self.assertTrue(row["target_case_disagreement"])
        execution["wasi"] = target(b"Seat 2\n")
        row = score_program(answer, outputs, execution, review_ok=True, structure_ok=True)
        self.assertTrue(row["success"])
        blocked_repair = {"protected_code": False, "valid_replacement": True}
        row = score_program(
            answer, outputs, execution, review_ok=True, structure_ok=True, repair=blocked_repair
        )
        self.assertFalse(row["success"])

    def test_missing_replies_stay_in_denominator(self):
        rows = [
            {"skill": "reading", "id": "one", "condition": "baseline",
             **score_reading(reply("Seat2"), "Seat 2")},
            {"skill": "reading", "id": "one", "condition": "alternative",
             **score_reading(reply("Seat 2"), "Seat 2")},
        ]
        result = paired_summary(rows, {"reading": ["one", "two"]})["reading"]
        self.assertEqual(result["pairs"], 2)
        self.assertEqual(result["attempted_pairs"], 1)
        self.assertEqual(result["gained"], ["one"])
        self.assertIsNone(result["exact_sign_p"])
        self.assertEqual(result["conditions"]["alternative"]["tokens_per_success"], 15)


if __name__ == "__main__":
    unittest.main()
