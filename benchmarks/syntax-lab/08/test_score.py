"""Offline scoring checks. The container and the model are never invoked."""

import re
import unittest
from unittest.mock import patch

import score
import study


TASKS = {name: task for skill, name, task in study.pairs("primary") if skill == "write"}
ROLL = TASKS["fresh-writing-v2/tasks/doubles"]
LAUNDRY = TASKS["header-writing/laundry"]


def reply(text, finish="stop"):
    return {"text": text, "finish": finish}


def passing(task):
    functions = [{"name": name, "signature": sig} for sig, name in
                 re.findall(r"(fn (\w+)\([^{}]+?) \{", task["source"])]
    output = [[0, expected + "\n"] for _, expected in task["cases"]]
    return dict(compiled=True, functions=functions, passed=len(output), inline_tests=True,
                native=output, wasi=output)


class Scoring(unittest.TestCase):
    def test_reading_is_exact(self):
        def correct(text, finish="stop"):
            return score.score({"expected": "a\nb"}, "read", "bare", reply(text, finish))["success"]
        self.assertTrue(correct("a\nb"))
        self.assertTrue(correct("a\nb\n"))
        self.assertFalse(correct("a\nb", "length"))
        for text in ["a\nb\n\n", " a\nb", "a b", "a\nb\r\n", "```\na\nb\n```"]:
            self.assertFalse(correct(text))

    @patch("isolate.suggest")
    @patch("isolate.evaluate")
    def test_review_and_gate_precede_compilation(self, run, suggest):
        write = (ROLL, "write", "bare")
        self.assertRaises(ValueError, score.score, *write, reply(ROLL["source"]))
        for answer in [reply(ROLL["source"], "length"), reply(ROLL["source"].replace(
                "if first == second", "if (first == second)")), reply('print("if ready")')]:
            self.assertFalse(score.score(*write, answer, reviewed=True)["compiled"])
        for attack in ["if true {} else if false", "if true //", "if true; test f()",
                       "if (true", "true", "if true { print(7) }", "if (true)"]:
            row = score.score(LAUNDRY, "repair", "bare", reply(attack), reviewed=True)
            self.assertFalse(row["success"] or row["exact"])
        run.assert_not_called()
        suggest.assert_not_called()

    @patch("isolate.evaluate")
    def test_exact_and_equivalent_repair_are_distinct(self, run):
        run.return_value = passing(LAUNDRY)
        for arm in study.ARMS:
            start, answer, end = study.damage(LAUNDRY, arm)
            for header in [answer, answer.replace("minutes == 0", "0 == minutes")]:
                row = score.score(LAUNDRY, "repair", arm, reply(header + "\n"), reviewed=True)
                self.assertTrue(row["success"])
                self.assertEqual(row["exact"], header == answer)
                run.assert_called_with(start + header + end, LAUNDRY["cases"])

    @patch("isolate.evaluate")
    def test_correct_output_is_insufficient(self, run):
        for task in TASKS.values():
            run.return_value = passing(task)
            self.assertTrue(score.evaluate(task, "bare", task["source"], reviewed=True)["success"])
        for name, before, after, error in [
            ("coinflip", "print(order(", "print(fake(", "helper"),
            ("hatrow", "for i", "fake i", "loop"),
        ]:
            task = TASKS["fresh-writing-v2/tasks/" + name]
            code = task["source"].replace(before, after) + "// " + before + "\ntest for i in 0..3 {}"
            self.assertEqual(score.requirements(task, code, passing(task)["functions"]), error)
        for change in [dict(inline_tests=False), dict(functions=[]), dict(passed=4), dict(wasi=[])]:
            run.return_value = passing(ROLL) | change
            row = score.evaluate(ROLL, "bare", ROLL["source"], reviewed=True)
            self.assertTrue(row["compiled"])
            self.assertFalse(row["success"])

    def test_purity_follows_exercise(self):
        for name, error in [("fresh-writing-v2/tasks/donations", "signature"),
                            ("mixed-writing/nickname", None)]:
            task = TASKS[name]
            functions = passing(task)["functions"]
            functions[0]["signature"] = functions[0]["signature"].removesuffix(" !pure")
            self.assertEqual(score.requirements(task, task["source"], functions), error)

    @patch("isolate.suggest")
    @patch("isolate.evaluate")
    def test_compiler_pass_is_separate(self, run, suggest):
        edit = dict(start=2, end=3, replace="B")
        self.assertEqual(score.apply_edits("éA", [edit]), "éB")
        self.assertRaises(ValueError, score.apply_edits, "éA", [edit, edit])
        run.side_effect = [dict(compiled=False, error="parse"), passing(ROLL)]
        suggest.return_value = [dict(start=0, end=2, replace="fn")]
        answer = reply("```blasto\n" + ROLL["source"].replace("fn", "xx") + "\n```")
        row = score.score(ROLL, "write", "bare", answer, reviewed=True)
        self.assertNotIn("corrected", row)
        run.assert_called_once()
        corrected = score.apply_edits(score.source(answer["text"]), row["edits"])
        result = score.evaluate(ROLL, "bare", corrected, reviewed=True)
        self.assertFalse(row["success"])
        self.assertTrue(result["success"])
        run.assert_called_with(ROLL["source"], ROLL["cases"])
        suggest.assert_called_once()


if __name__ == "__main__":
    unittest.main()
