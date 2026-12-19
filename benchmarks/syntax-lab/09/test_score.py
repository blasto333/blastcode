"""Offline invariants. No model, compiler invocation or access to recorded replies."""
from pathlib import Path
import unittest
from unittest.mock import patch

from plan import ARMS, HOLE, digest, frozen, load_row, render
import score
from summarize import summarize


class Scoring(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cases = frozen()[0]["cases"]

    def test_exact_read(self):
        case = self.cases[0]
        expected = case["expected"][0][1]
        for suffix in ("", "\n", "\n\n", " ", "\r\n"):
            item = dict(variant="if", text=expected + suffix, finish="stop")
            self.assertEqual(score.read_score(item, case)["success"], suffix in ("", "\n"))
        item.update(text=expected, finish="length")
        self.assertFalse(score.read_score(item, case)["success"])

    def test_repairs(self):
        for case in self.cases:
            if "repair" not in case["skills"]:
                continue
            for arm in ARMS:
                source, expr = render(case, arm)
                self.assertTrue(score.within_hole(expr), case["id"])
                self.assertEqual(digest(source.replace(expr, HOLE)), case["broken_sha256"])
        self.assertTrue(score.within_hole('x ? "//;(" : f(a, b)'))
        for bad in ["x, y", 'x); print("oops"', "x //", "x; test a == b", "x)",
                    "(x]", "fn f() { 1 }", "x\nlet y = 1", "x); fail(1", '"x']:
            self.assertFalse(score.within_hole(bad), bad)
        self.assertEqual(score.parens('fn f() { g((a), ")") } // ('), 3)

    def test_protected(self):
        case = next(c for c in self.cases if "repair" in c["skills"])
        item = dict(id=case["id"], skill="repair", variant="if", text="a, b", finish="stop")
        with patch.object(score.isolate, "evaluate", side_effect=AssertionError):
            result = score.code_score(item, case, {"skip": {}}, [])
            self.assertFalse(result["protected"] or result["success"] or result["exact"])
        with self.assertRaises(ValueError):
            score.isolate.evaluate(Path("missing"), "unreviewed")

    def test_limits(self):
        case = next(c for c in self.cases if "repair" in c["skills"])
        _, exact = render(case, "if")
        item = dict(id=case["id"], skill="repair", variant="if", text=exact, finish="length")
        self.assertFalse(score.code_score(item, case, {}, [])["exact"])
        item["finish"] = "stop"
        failure = dict(code=124, out="", err="wall timeout")
        with patch.object(score.isolate, "evaluate", return_value={"check": failure}):
            stats = score.code_score(item, case, {"skip": {}}, ["unused"])
            self.assertFalse(stats["success"] or stats["build"])
            self.assertEqual(stats["check_code"], 124)

    def test_signatures(self):
        row = load_row(next(c for c in self.cases if c["id"] == "cards-writing.json:bowls"))
        functions = [{"name": "main", "signature": "fn main(red:u32,blue:u32)"},
                     {"name": "larger", "signature": "fn larger(red:u32,blue:u32)->u32 !pure"}]
        self.assertTrue(score.signatures(dict(functions=functions), row))
        for bad in ["fn larger(red:u32,blue:u32)->u32", "fn larger(blue:u32,red:u32)->u32 !pure"]:
            functions[1]["signature"] = bad
            self.assertFalse(score.signatures(dict(functions=functions), row))

    def test_counts(self):
        sample = [dict(id=str(i), family="example", skill="read", variant=v,
                       success=s, reason="output", finish="stop", paren_pairs=0,
                       usage=dict(prompt_tokens=4, completion_tokens=1))
                  for i, pair in enumerate([(True, True), (False, True), (True, False), (False, False)])
                  for v, s in zip(ARMS, pair)]
        result = summarize(sample)["skills"]["read"]
        self.assertEqual(result["paired"]["success"]["gain_ids"], ["1"])
        self.assertEqual(result["paired"]["success"]["loss_ids"], ["2"])
        self.assertEqual(result["arms"]["if"]["tokens"]["per_success"]["combined"], 10)
        for incomplete in [sample[:-1], sample + sample[:1]]:
            with self.assertRaises(ValueError):
                summarize(incomplete)


if __name__ == "__main__":
    unittest.main()
