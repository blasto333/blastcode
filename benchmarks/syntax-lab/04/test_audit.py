"""Offline tests, including failure paths that must remain in the denominator."""
import json
import unittest

from audit import outcome, recount, sign_test, spelling_counts
from spellings import translate
from study import HERE, verify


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
            clean = exact.removesuffix("\n")
            for text, ok in ((exact, True), (clean, True), (clean + "\n", True),
                             (f"```blasto\n{clean}\n```", True), (clean + "\n\n", False),
                             (clean + " ", False), ("// added\n" + clean, False),
                             (body["messages"][1]["content"], False)):
                result = outcome(dict(arm=arm, text=text, finish="stop"), row, skill)
                self.assertEqual(result["success"], ok)
                self.assertEqual(result["raw_exact"], text == exact)
            unfinished = dict(arm=arm, text=exact, finish="length")
            self.assertFalse(outcome(unfinished, row, skill)["success"])

    def test_mixed_is_distinct_from_opposite(self):
        mixed = spelling_counts("fn main(name: str, ready: boolean) {}", "short")
        self.assertEqual(mixed, dict(mixed=True, opposite_only=False))
        wrong = spelling_counts("fn main(name: str, ready: bool) {}", "long")
        self.assertEqual(wrong, dict(mixed=False, opposite_only=True))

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
