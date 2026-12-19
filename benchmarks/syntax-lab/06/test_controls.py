"""Check both dialects against the fixtures and the unchanged compiler, without a model."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from dialect import lower, updates, variant
from execute import evaluate
from study import ARMS, damage, fixtures, inputs, spelling, studies, verify


class Controls(unittest.TestCase):
    def test_requests(self):
        for pair in verify()["pairs"]:
            self.assertNotEqual(*pair["request_sha256"].values())

    def test_all_sources(self):
        # The same bytes, arguments and compiler mean one execution per target suffices.
        for _, key, row in fixtures():
            if "source" not in row:
                continue
            with self.subTest(key=key):
                src = row["source"]
                alt = variant(src)
                self.assertEqual(spelling(src, "plus"), alt)
                self.assertTrue(updates(src, "current"))
                self.assertEqual(updates(src, "current"), updates(alt, "plus"))
                for arm, right, wrong in [("current", src, alt), ("plus", alt, src)]:
                    self.assertRaises(ValueError, lower, wrong, arm)
                    self.assertEqual(lower(right, arm), src)
                    broken = lower("".join(damage(src, arm)), arm)
                    self.assertNotEqual(broken, src)
                    self.assertEqual(broken, "".join(damage(src, "current")))
                outcome = evaluate(src, *inputs(row))
                self.assertTrue(outcome["success"], outcome["diagnostics"])

    def test_damage(self):
        # A legal overwrite must be observable on at least one saved input.
        # Watercan and plants can stall, so retain the sandbox CPU limit.
        for skill, key, row in studies():
            if skill == "repair":
                with self.subTest(key=key):
                    broken = "".join(damage(row["source"], "current"))
                    result = evaluate(broken, *inputs(row))
                    self.assertTrue(result["compiled"], result)
                    for outcome in result["targets"].values():
                        self.assertFalse(all(outcome["cases"]), key)

    def test_checked_addition(self):
        src = next(row["source"] for _, key, row in fixtures() if key == "paired-reading/stamps")
        for arm in ARMS:
            with self.subTest(arm=arm):
                # The existing u8 program prints the old value before the update.
                code = lower(spelling(src, arm), arm)
                result = evaluate(code, [[["248", "7"], "248\n255"], [["249", "7"], "249\n0"]],
                                  ["u8", "u8"])
                self.assertEqual(result["passed"], 1, result)
                self.assertEqual({d["target"] for d in result["diagnostics"]}, {"native", "wasi"})
                for error in result["diagnostics"]:
                    self.assertEqual(error["case"], 1)
                    self.assertNotEqual(error["exit"], 0)
                    self.assertEqual(error["stdout"], "249\n")
                    self.assertIn("attempt to add with overflow", error["stderr"])
                bad = spelling(src, arm).replace("gift;", "false;")
                result = evaluate(lower(bad, arm), [[["1", "2"], ""]], ["u8", "u8"])
                self.assertTrue(result["type_error"], result)
                self.assertFalse(result["compiled"])


if __name__ == "__main__":
    unittest.main()
