"""Audit the focused guides without a model, compiler or network."""
from collections import Counter
import json
from pathlib import Path
import tempfile
import unittest

import cards_summary
import labels_records
import paired_summary
import verify_data

HERE = Path(__file__).resolve().parent


class Focus(unittest.TestCase):
    def test_held_out_programs(self):
        seen, ids = {}, set()
        for pattern in ("*train.json", "*reading.json", "*writing.json", "text-transfer.json"):
            for path in HERE.glob(pattern):
                if path.name not in ("focus-train.json", "focus-reading.json", "focus-writing.json"):
                    for task in verify_data.rows(path.name):
                        if "source" in task:
                            seen[task["source"].strip()] = f"{path.name}/{task['id']}"

        def check_new(task):
            source = task["source"].strip()
            self.assertIsNone(seen.get(source), f"{task['id']} repeats {seen.get(source)}")
            seen[source] = task["id"]

        for task in verify_data.rows("focus-train.json"):
            check_new(task)
        for skill, groups in (("reading", ("words", "choices", "helpers", "loops")),
                              ("writing", ("labels", "lines", "decisions", "helpers"))):
            tasks = verify_data.rows(f"focus-{skill}.json")
            self.assertEqual(Counter(t["group"] for t in tasks), dict.fromkeys(groups, 8))
            for task in tasks:
                self.assertNotIn(task["id"], ids)
                ids.add(task["id"])
                check_new(task)
                if skill == "writing":
                    self.assertEqual(len({tuple(args) for args, _ in task["cases"]}), 5)
                    for args, _ in task["cases"]:
                        self.assertEqual(len(args), len(task["params"]))

    def test_records(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "trials"
            records = HERE / "focus-records.jsonl"
            with records.open("rb") as stream:
                labels_records.unpack(stream, root, focus=True)
            self.assertEqual(b"".join(labels_records.pack(root, focus=True)), records.read_bytes())
            reviews = json.loads((HERE / "focus-review.json").read_bytes())
            expected = json.loads((HERE / "focus-results.json").read_bytes())
            self.assertEqual(cards_summary.study(root, reviews, focus=True), expected)
            self.assertEqual(cards_summary.study(root, None, focus=True), dict.fromkeys(reviews))
            with self.assertRaises(ValueError):
                cards_summary.study(root, {**reviews, "extra": True}, focus=True)
            if reviews:
                with self.assertRaises(ValueError):
                    cards_summary.study(root, dict.fromkeys(reviews), focus=True)

            runs = expected["runs"]
            self.assertEqual(len(runs), 10)
            self.assertEqual(len(expected["changes"]), 16)
            self.assertEqual(runs["read-focus"]["context_sha256"], runs["read-adapter"]["context_sha256"])
            for name in ("public", "cards", "focus"):
                after = runs[f"write-{name}-after"]
                self.assertEqual((after["prompt_tokens"], after["completion_tokens"]), (0, 0))
            for pair in ("read-public to read-focus", "read-focus to read-adapter",
                         "write-public to write-focus", "write-public-after to write-focus-after",
                         "write-public to write-focus-after", "write-focus to write-focus-after"):
                self.assertIn(pair, expected["changes"])

            for name, field, value in [("read-focus", "prompt_sha256", "changed"),
                                       ("read-adapter", "context_sha256", runs["read-named"]["context_sha256"]),
                                       ("read-named", "model", "different"),
                                       ("write-focus", "tool_calls", []),
                                       ("write-public", "compiler_edits", []),
                                       ("write-cards-after", "text", "unexplained copy")]:
                with self.subTest(name=name, field=field):
                    path = next((root / name).glob("*.json"))
                    original = path.read_bytes()
                    reply = json.loads(original)
                    reply[field] = value
                    path.write_bytes(labels_records.encode(reply))
                    with self.assertRaises(ValueError):
                        cards_summary.study(root, reviews, focus=True)
                    path.write_bytes(original)

            path = next((root / "read-focus").glob("*.json"))
            original = path.read_bytes()
            path.write_bytes(labels_records.encode(dict(json.loads(original), text=None)))
            with self.assertRaisesRegex(ValueError, "Expected a text reply"):
                cards_summary.study(root, reviews, focus=True)
            path.write_bytes(original)

            # Extra flags must fail even when they leave the saved totals unchanged.
            path = root / "write-focus.json"
            original = path.read_bytes()
            tasks = verify_data.rows("focus-writing.json")
            index = next(i for i, task in enumerate(tasks) if not task.get("helper"))
            for field in ("declares_helper", "tests"):
                with self.subTest(field=field):
                    rows = json.loads(original)
                    rows[index][field] = True
                    path.write_bytes(labels_records.encode(rows))
                    with self.assertRaises(ValueError):
                        paired_summary.summarize(root, "write-focus", "focus-write.txt", set(), study="focus")
            path.write_bytes(original)

            # Keep both the aggregate and each reply's own usage consistent.
            # Only a per-task comparison with the untuned run catches this.
            report = root / "read-adapter.json"
            data = json.loads(report.read_bytes())
            for row, change in zip(data["rows"][:2], (1, -1), strict=True):
                path = root / "read-adapter" / (row["id"] + ".json")
                reply = json.loads(path.read_bytes())
                reply["usage"]["prompt_tokens"] += change
                reply["usage"]["total_tokens"] += change
                row["prompt_tokens"] += change
                path.write_bytes(labels_records.encode(reply))
            report.write_bytes(labels_records.encode(data))
            with self.assertRaises(ValueError):
                cards_summary.study(root, reviews, focus=True)


if __name__ == "__main__":
    unittest.main()
