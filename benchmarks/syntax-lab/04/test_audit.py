"""Offline tests, including failure paths that must remain in the denominator."""
import json
import unittest
from unittest.mock import patch

from audit import outcome, recount, sign_test, spelling_counts
from spellings import translate
from measure import writing
from study import HERE, damaged, digest, verify


class Audit(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rows = verify()[1]

    def test_exact_output(self):
        row = self.rows["reading", "cards-reading.json:track", "short"][0]
        for ending, finished, ok in (("", "stop", True), ("\n", "stop", True),
                                     ("\n\n", "stop", False), (" ", "stop", False),
                                     ("", "length", False)):
            record = dict(arm="short", finish=finished, text=row["expected"] + ending)
            self.assertEqual(outcome(record, row, "reading")["success"], ok)

    def test_protected_repair(self):
        for (skill, _, arm), (row, body) in self.rows.items():
            if skill != "repair":
                continue
            exact = translate(row["source"], "short", arm)
            kind = "text" if "TYPE stands for text." in body["messages"][1]["content"] else "boolean"
            clean = exact.removesuffix("\n")
            wrong = damaged(clean, arm, kind).replace("TYPE", "String")
            wrong_result = outcome(dict(arm=arm, text=wrong, finish="stop"), row, skill, kind)
            self.assertTrue(wrong_result["wrong_word_only"])
            self.assertFalse(wrong_result["outside_slot"])
            for text, ok in ((exact, True), (clean, True), (clean + "\n", True),
                             (f"```blasto\n{clean}\n```", True), (clean + "\n\n", False),
                             (clean + " ", False), ("// added\n" + clean, False),
                             (body["messages"][1]["content"], False)):
                result = outcome(dict(arm=arm, text=text, finish="stop"), row, skill, kind)
                self.assertEqual(result["success"], ok)
                self.assertEqual(result["raw_exact"], text == exact)
            unfinished = dict(arm=arm, text=exact, finish="length")
            self.assertFalse(outcome(unfinished, row, skill, kind)["success"])

    def test_mixed_is_distinct_from_opposite(self):
        mixed = spelling_counts("fn main(name: str, ready: boolean) {}", "short")
        self.assertEqual(mixed, dict(mixed=True, opposite_only=False))
        wrong = spelling_counts("fn main(name: str, ready: bool) {}", "long")
        self.assertEqual(wrong, dict(mixed=False, opposite_only=True))

    @patch("evaluate.score")
    def test_review_binds_source_and_suggestions(self, mock_score):
        key = "text-writing.json:payload"
        task, body = self.rows["writing", key, "short"]
        text = task["source"]
        record = dict(skill="writing", key=key, arm="short", text=text,
                      finish="stop", request_sha256=digest(body))
        review = dict(safe=False, sha256=digest(text))
        decisions = {key: {"short": {"first": review, "corrected": review}}}
        writing([record], self.rows, decisions, corrections=False)
        self.assertEqual(record["first"]["error"], "unsafe")
        review["safe"] = True
        record["first"]["suggestion"] = text + "// unreviewed"
        with self.assertRaises(ValueError):
            writing([record], self.rows, decisions, corrections=True)
        record["text"] = text + "// changed"
        with self.assertRaises(ValueError):
            writing([record], self.rows, decisions, corrections=False)
        mock_score.assert_not_called()

    def test_pairing(self):
        self.assertEqual(sign_test(0, 0), 1)
        self.assertEqual(sign_test(4, 0), 0.125)
        self.assertEqual(sign_test(1, 4), sign_test(4, 1))
        records = [json.loads(line) for line in (HERE / "records.jsonl").read_text().splitlines()]
        reading = [r for r in records if r["skill"] == "reading"]
        with self.assertRaises(KeyError):
            recount(reading[:-1], ["reading"])
        with self.assertRaises(ValueError):
            recount(reading + reading[:1], ["reading"])


if __name__ == "__main__":
    unittest.main()
