"""Validate saved example-guide trials without a model, compiler or network."""
from collections import Counter
import json
from pathlib import Path
import tempfile
import unittest

import cards_summary
import labels_records
import verify_data

HERE = Path(__file__).resolve().parent


class Cards(unittest.TestCase):
    def test_separate_tasks(self):
        training = {t["source"].strip() for f in ("train.json", "text-train.json", "read-train.json")
                    for t in verify_data.rows(f)}
        seen = set()
        for skill, groups in (("reading", ("words", "choices", "helpers", "loops")),
                              ("writing", ("labels", "lines", "decisions", "helpers"))):
            tasks = verify_data.rows(f"cards-{skill}.json")
            self.assertEqual(Counter(t["group"] for t in tasks), dict.fromkeys(groups, 8))
            for task in tasks:
                source = task["source"].strip()
                self.assertNotIn(source, training)
                self.assertNotIn(source, seen)
                seen.add(source)
                if skill == "writing":
                    self.assertEqual(bool(task.get("helper")), task["group"] == "helpers")
                    self.assertEqual(len(task["cases"]), 5)
                    self.assertEqual(len({tuple(args) for args, _ in task["cases"]}), 5)
                    for args, _ in task["cases"]:
                        self.assertEqual(len(args), len(task["params"]))

    def test_records(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "trials"
            records = HERE / "cards-records.jsonl"
            with records.open("rb") as stream:
                labels_records.unpack(stream, root, cards=True)
            self.assertEqual(b"".join(labels_records.pack(root, cards=True)), records.read_bytes())
            reviews = json.loads((HERE / "cards-review.json").read_bytes())
            expected = json.loads((HERE / "cards-results.json").read_bytes())
            self.assertEqual(cards_summary.study(root, reviews), expected)
            self.assertEqual(cards_summary.study(root, None), dict.fromkeys(reviews))
            with self.assertRaises(ValueError):
                cards_summary.study(root, {**reviews, "unknown": True})
            self.assertEqual(len(expected["runs"]), 12)
            self.assertEqual(len(expected["changes"]), 13)
            for name, run in expected["runs"].items():
                if name.endswith("-after"):
                    self.assertEqual((run["prompt_tokens"], run["completion_tokens"]), (0, 0))

            # Ordered and named requests have the same guide but different prompts.
            path = next((root / "read-guide").glob("*.json"))
            original = path.read_bytes()
            named = (root / "read-named" / path.name).read_bytes()
            path.write_bytes(named)
            with self.assertRaises(ValueError):
                cards_summary.study(root, reviews)
            path.write_bytes(original)

            # Reject a changed model, a new request and an unexplained copy.
            for name, field, value in [("read-adapter", "model", "different"),
                                       ("write-cards", "prompt_sha256", "other"),
                                       ("read-named", "tool_calls", []),
                                       ("write-public", "compiler_edits", []),
                                       ("write-short-after", "text", "invented answer")]:
                path = next((root / name).glob("*.json"))
                original = path.read_bytes()
                reply = json.loads(original)
                reply[field] = value
                path.write_bytes(labels_records.encode(reply))
                with self.assertRaises(ValueError):
                    cards_summary.study(root, reviews)
                path.write_bytes(original)


if __name__ == "__main__":
    unittest.main()
