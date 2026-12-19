"""Audit the independent follow-up offline without running model replies."""
from collections import Counter
import json
from pathlib import Path
import tempfile
import unittest

import cards_summary
import generate
import labels_records
from mixed_summary import reviewed_writing
from verify_data import rows

HERE = Path(__file__).resolve().parent


class FreshV2(unittest.TestCase):
    def test_holdouts(self):
        seen = {task["source"].strip()
                for pattern in ("*train.json", "*reading.json", "*writing.json", "text-transfer.json")
                for path in HERE.glob(pattern) for task in rows(path) if "source" in task}
        for group in ("helpers", "loops", "mixed", "generated"):
            for path in (HERE / "training-v2" / group).glob("*.json"):
                seen.update(t["source"].strip() for t in rows(path))
        for reading, groups in ((True, ("words", "choices", "helpers", "loops")),
                                (False, ("formatting", "conditions", "loops", "helpers"))):
            tasks = rows(generate.suite_path("fresh-v2", reading))
            self.assertEqual(len(tasks), 32)
            if not reading:
                self.assertEqual(sum(len(t["cases"]) for t in tasks), 160)
            self.assertEqual(Counter(t["group"] for t in tasks), dict.fromkeys(groups, 8))
            for task in tasks:
                source = task["source"].strip()
                self.assertNotIn(source, seen, task["id"])
                seen.add(source)
                if not reading:
                    self.assertIs(task.get("loop", False), task["group"] == "loops")
                    self.assertEqual(bool(task.get("helper")), task["group"] == "helpers")
                    self.assertEqual(len(task["cases"]), 5)
                    self.assertEqual(len({tuple(args) for args, _ in task["cases"]}), 5)
                    for args, _ in task["cases"]:
                        self.assertEqual(len(args), len(task["params"]))

    def test_loop_and_helper_reviews(self):
        tasks = rows(generate.suite_path("fresh-v2", reading=False))
        scores = [dict(checked_pass=True, finish="stop", reply_sha256="example") for _ in tasks]
        required = {}
        reviewed_writing(tasks, scores, {}, required, None)
        expected = {t["id"] + "/example" for t in tasks if t["group"] in ("helpers", "loops")}
        self.assertEqual(required, dict.fromkeys(expected))
        with self.assertRaises(ValueError):
            reviewed_writing(tasks, scores, {}, {}, required)
        run = {}
        reviews = {t["id"] + "/example": True if t.get("helper") else "No loop"
                   for t in tasks if t.get("helper") or t.get("loop")}
        reviewed_writing(tasks, scores, run, {}, reviews)
        self.assertEqual(run["correct_by_group"]["helpers"], 8)
        self.assertEqual(run["correct_by_group"]["loops"], 0)
        self.assertEqual(run["complete"], 24)

    def test_records(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "trials"
            records = HERE / "fresh-v2-records.jsonl"
            with records.open("rb") as stream:
                labels_records.unpack(stream, root, fresh_v2=True)
            replies = list(labels_records.pack(root, fresh_v2=True))
            self.assertEqual(len(replies), 224)
            self.assertEqual(Counter(json.loads(line)["run"] for line in replies),
                             dict.fromkeys(labels_records.FOCUS, 32))
            self.assertEqual(b"".join(replies), records.read_bytes())

            reviews = json.loads((HERE / "fresh-v2-review.json").read_bytes())
            expected = json.loads((HERE / "fresh-v2-results.json").read_bytes())
            self.assertEqual(cards_summary.study(root, reviews, fresh_v2=True), expected)
            self.assertEqual(cards_summary.study(root, None, fresh_v2=True), dict.fromkeys(reviews))
            with self.assertRaises(ValueError):
                cards_summary.study(root, {**reviews, "extra": True}, fresh_v2=True)
            if reviews:
                with self.assertRaises(ValueError):
                    cards_summary.study(root, dict.fromkeys(reviews), fresh_v2=True)

            runs = expected["runs"]
            self.assertEqual(len(runs), 10)
            self.assertEqual(len(expected["changes"]), 16)
            self.assertEqual(runs["read-focus"]["context_sha256"], runs["read-adapter"]["context_sha256"])
            for name, run in runs.items():
                with self.subTest(run=name):
                    self.assertEqual(run["total"], 32)
                    self.assertEqual(sum(run["correct_by_group"].values()), len(run["correct_ids"]))
                    if name.startswith("write-"):
                        self.assertEqual(run["cases"], 160)
                        self.assertEqual(run["complete"], len(run["correct_ids"]))
                    if name.endswith("-after"):
                        self.assertEqual((run["prompt_tokens"], run["completion_tokens"]), (0, 0))

            # Neither a loop nor a helper can opt out of source review.
            path = root / "write-focus.json"
            original = path.read_bytes()
            tasks = rows(generate.suite_path("fresh-v2", reading=False))
            for group in ("loops", "helpers"):
                with self.subTest(group=group):
                    scores = json.loads(original)
                    index = next(i for i, task in enumerate(tasks) if task["group"] == group)
                    scores[index]["needs_source_review"] = False
                    path.write_bytes(labels_records.encode(scores))
                    with self.assertRaises(ValueError):
                        cards_summary.study(root, reviews, fresh_v2=True)
                    path.write_bytes(original)


if __name__ == "__main__":
    unittest.main()
