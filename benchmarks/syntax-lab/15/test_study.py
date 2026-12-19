"""Offline invariants. No model requests or candidate executions."""
import json
import unittest

import execute
import report as score
import study


class PlanTests(unittest.TestCase):
    def test_frozen_inputs(self):
        plan = json.loads((study.HERE/"protocol.json").read_bytes())
        tasks = {k: row for k, _, _, _, row in study.exercises()}
        self.assertEqual(len(tasks), 96)
        for item in plan["items"]:
            row = tasks[item["id"]]
            self.assertEqual(study.digest(row["source"]), item["source_sha256"])
            self.assertEqual(study.digest(execute.cases(row)), item["behavior_sha256"])
            if item["stage"] != "controls":
                broken = study.damage(row)
                self.assertEqual(study.digest(broken), item["broken_sha256"])
                self.assertEqual(list(execute.locate(broken)), item["region"])
                for arm, answer in zip(study.ARMS, (row["source"].split("\n\n")[0],
                                                   row["source"].splitlines()[1].strip())):
                    result = execute.evaluate(broken, arm, answer)
                    self.assertEqual(result["candidate"], row["source"])

    def test_prompt_pairs_and_exclusion(self):
        for stage, n in (("controls", 64), ("primary", 21), ("repeat", 11)):
            requests = list(study.requests(stage))
            self.assertEqual(len(requests), 2*n)
            for (key, a, left), (other, b, right) in zip(requests[::2], requests[1::2]):
                self.assertEqual(key, other)
                self.assertNotEqual(a, b)
                if stage == "controls":
                    self.assertEqual(left, right)
                else:
                    for arm, req in [(a, left), (b, right)]:
                        user = req["messages"][1]
                        self.assertTrue(user["content"].endswith(study.FORM[arm]))
                        user["content"] = user["content"].removesuffix(study.FORM[arm])
                    self.assertEqual(left, right)
                # Poison the withheld fields. No answer can affect any request.
                row = next(t for k, _, _, _, t in study.exercises() if k == key)
                row.update(expected="FORBIDDEN", cases="FORBIDDEN", tests="FORBIDDEN")
                if key.startswith("writing/"):
                    row["source"] = "FORBIDDEN"
                if key.startswith("repair/"):
                    row["source"] = study.damage(row).replace("?body", "FORBIDDEN")
                req = study.request(key.split("/")[0], row, a, {})
                self.assertNotIn("FORBIDDEN", json.dumps(req))


class ScoringTests(unittest.TestCase):
    def test_exact_output(self):
        self.assertTrue(score.output_matches(" a \n", " a "))
        self.assertTrue(score.output_matches(" a ", " a "))
        for reply in ("a", " a \n\n", " a \r\n", " a"):
            self.assertFalse(score.output_matches(reply, " a "))

    def test_code_contract(self):
        self.assertEqual(execute.code("```blasto\nx\n```"), "x")
        for reply in ("```rust\nx\n```", "here\n```\nx\n```"):
            self.assertNotEqual(execute.code(reply), "x")

    def test_same_line_check_is_protected(self):
        # Existing fixture from src/frontend.rs.
        src = "fn f()->u8 {1} test f() == 1 fn main() { print(f()) }"
        record = dict(id="writing/fresh:download", finish="stop", answer=src)
        self.assertIsNone(execute.proposal(record, {})["candidate"])
        self.assertFalse(execute.submitted_test('print("test") // test'))
        self.assertTrue(execute.submitted_test('print("test") } test f() == 1'))
        self.assertFalse(execute.submitted_test('print("""test""")'))

    def test_behavior_cannot_override_signature_or_required_work(self):
        row = next(row for key, *_, row in study.exercises() if key == "writing/fresh:league")
        src = row["source"]
        passed = {"behavior": True}
        for wrong in (src.replace("wins", "victories"), src.replace(" !pure", ""),
                      src.replace("points", "other"), src.replace("u32", "i32")):
            self.assertFalse(score.complete(wrong, row, passed, {}))
        review = {"league": {study.digest(src): {"meets_requirement": False}}}
        self.assertFalse(score.complete(src, row, passed, review))

    def test_simultaneous_utf8_edits(self):
        edits = [dict(start=3, end=4, replace="B"), dict(start=2, end=3, replace="one")]
        self.assertEqual(execute.edited("πab", edits), "πoneB")
        with self.assertRaises(ValueError):
            execute.edited("πab", edits * 2)

    def test_target_parity(self):
        row = {"cases": [[[], "yes"], [[], "no"]]}
        run = dict(source=study.digest("src"), native=True, wasi=True, check=True,
                   outputs=[["yes\n", "yes\n"], ["no\n", "no"]], errors=[])
        result = score.behavior(run, "src", row)
        self.assertEqual(result["inputs"], 1)
        self.assertFalse(result["behavior"])
        self.assertTrue(result["disagreement"])
        run["outputs"][1][1] = "no\n"
        self.assertTrue(score.behavior(run, "src", row)["behavior"])
        run["errors"].append("nonempty stderr")
        self.assertFalse(score.behavior(run, "src", row)["behavior"])

    def test_failures_charged_and_gain_direction(self):
        def record(success):
            return dict(success=success, prompt=5, completion=2)
        summary = score.summarize({
            "a": dict(function=record(True), expression=record(False)),
            "b": dict(function=record(False), expression=record(False)),
        })
        self.assertFalse(score.repeat_due(summary))
        self.assertEqual(summary["paired"]["success"]["losses"], ["a"])
        self.assertEqual(summary["function"]["tokens_per_success"], 14)
        self.assertIsNone(summary["expression"]["tokens_per_success"])

    def test_collateral_is_not_a_gain(self):
        rows = {"a": {"function": {"collateral": False}, "expression": {"collateral": True}}}
        pair = score.pairs(rows, "collateral")
        self.assertEqual(pair["expression_only"], ["a"])
        self.assertEqual(pair["function_only"], [])


if __name__ == "__main__":
    unittest.main()
