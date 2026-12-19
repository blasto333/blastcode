"""Exercise strict scoring and replay the archived checks without running answers."""
import json
import unittest

from collect import HERE, PLAN, fixtures
from score import is_prediction, overflow_control, passed, report, splice, targets


class Scores(unittest.TestCase):
    def test_exact_print(self):
        self.assertTrue(is_prediction("7", "7"))
        self.assertTrue(is_prediction("7\n", "7"))
        for extra in (" 7", "7 ", "7\n\n", "7\r\n", "Output: 7"):
            self.assertFalse(is_prediction(extra, "7"))
        self.assertFalse(passed({"returncode": 0, "stdout": "7"}, "7"))

    def test_missing_branch(self):
        case = PLAN["cases"]["missing"]

        def runs():
            return {"build": True, "runs": [{"returncode": 0, "stdout": s + "\n"}
                                           for s in case["saved"].values()]}

        for target in ("native", "wasi"):
            for status, text in ((0, "0\n"), (0, ""), (1, "Missing\n"), (101, "")):
                evidence = {"native": runs(), "wasi": runs()}
                self.assertTrue(targets(case, evidence))
                evidence[target]["runs"][-1] = {"returncode": status, "stdout": text}
                self.assertFalse(targets(case, evidence))

    def test_overflow_control(self):
        run = {"returncode": 101, "stdout": "", "stderr": "attempt to add with overflow"}
        self.assertEqual(overflow_control(run), 101)
        for change in ({"returncode": 0}, {"stdout": "0\n"}, {"stderr": "timed out"}):
            with self.assertRaises(ValueError):
                overflow_control(run | change)

    def test_only_index_expression_is_editable(self):
        case = PLAN["cases"]["trail"]
        original = fixtures()["trail"]["source"]
        for arm, good, other in (("bracket", "places[stop]", "places.get(stop)"),
                                 ("get", "places.get(stop)", "places[stop]")):
            fixed, exact = splice(original, case, arm, good + "\n")
            self.assertEqual(fixed, original.replace(case["rhs"], good))
            self.assertTrue(exact)
            self.assertFalse(splice(original, case, arm, good + " ")[1])
            for bad in (other, "0", good.replace("stop", "0"), good.replace("places", "items"),
                        f"`{good}`", good + "\n\n", good + " //", good + ' { print(0) } else {}',
                        good + "\ntest f() == 0", original):
                with self.subTest(bad=bad), self.assertRaises(ValueError):
                    splice(original, case, arm, bad)

    def test_offline_replay(self):
        with (HERE / "checks.jsonl").open() as log:
            self.assertEqual(report(log), json.loads((HERE / "results.json").read_bytes()))


if __name__ == "__main__":
    unittest.main()
