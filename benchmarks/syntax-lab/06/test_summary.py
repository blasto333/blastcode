"""Tests of scoring boundaries that do not run a compiler or model."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from summary import compare, prediction, validate, verify_build, wilson


class Summary(unittest.TestCase):
    def test_output(self):
        p = {"cases": [[[], "a \nb"]]}
        for text in ("a \nb", "a \nb\n"):
            self.assertTrue(prediction(p, dict(text=text, finish="stop"))["success"])
            self.assertFalse(prediction(p, dict(text=text, finish="length"))["success"])
        for text in ("a\nb", "a \nb\n\n", "a \nb ", "a \nb\r\n", "```\na \nb\n```"):
            self.assertFalse(prediction(p, dict(text=text, finish="stop"))["success"])

    def test_stale_check(self):
        pair = {"id": "fixture", "cases": [[[], "1"]]}
        target = dict(cases=[True], compiled=True, inline_tests=True)
        outcome = dict(params_match=True, diagnostics=[], targets=dict(native=target, wasi=target))
        first = verify_build(outcome)("reviewed", pair)
        validate(first, first, pair)
        for field, value in (("program_sha256", "different"), ("passed", 0), ("success", False)):
            self.assertRaises(ValueError, validate, first, first | {field: value}, pair)

    def test_pairs(self):
        outcomes = {i: {"current": {"success": i in (0, 1)}, "plus": {"success": i in (1, 2)}}
                    for i in range(4)}
        score = compare(outcomes)
        self.assertEqual(score["ids"], dict(losses=[0], both=[1], gains=[2], neither=[3]))
        self.assertEqual(score["sign_p"], 1)
        self.assertEqual(wilson(0, 10), [0, 0.2775])
        self.assertEqual(wilson(10, 10), [0.7225, 1])


if __name__ == "__main__":
    unittest.main()
