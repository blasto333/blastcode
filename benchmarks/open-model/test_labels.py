"""Check saved evidence and train/test separation without a model or program execution."""
import json
from pathlib import Path
import re
import tempfile
import unittest

import generate
import labels_records
import labels_summary
import spacing_summary

HERE = Path(__file__).resolve().parent


class Labels(unittest.TestCase):
    def test_frozen_runs(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "trials"
            records = HERE / "labels-records.jsonl"
            with records.open("rb") as stream:
                labels_records.unpack(stream, root)
            self.assertEqual(b"".join(labels_records.pack(root)), records.read_bytes())
            self.assertEqual(labels_summary.study(root), json.loads((HERE / "labels-results.json").read_bytes()))

            # A reply with the same task ID but a different prompt must fail.
            path = root / "write-quoted" / "herb.json"
            original = json.loads(path.read_bytes())
            plain = json.loads((root / "write-guide" / path.name).read_bytes())
            path.write_text(json.dumps(dict(original, prompt_sha256=plain["prompt_sha256"])))
            with self.assertRaises(ValueError):
                labels_summary.study(root)

    def test_spacing_runs(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "trials"
            records = HERE / "spacing-records.jsonl"
            with records.open("rb") as stream:
                labels_records.unpack(stream, root, spacing=True)
            self.assertEqual(b"".join(labels_records.pack(root, spacing=True)), records.read_bytes())
            self.assertEqual(spacing_summary.study(root), json.loads((HERE / "spacing-results.json").read_bytes()))

            # Replacing the first reply must invalidate the comparison.
            path = root / "literal-adapter" / "campsite.json"
            path.write_bytes((root / "separate-adapter" / path.name).read_bytes())
            with self.assertRaises(ValueError):
                spacing_summary.study(root)

    def test_only_spacing_changes(self):
        tasks = json.loads((HERE / "spacing-writing.json").read_bytes())
        groups = ("before", "after", "between", "around")
        changes = ("upper", "lower", "trim", "replace")
        self.assertCountEqual([(t["group"], t["change"]) for t in tasks],
                              [(group, change) for group in groups for change in changes])
        for task in tasks:
            control = generate.writing_prompt(task)
            expected = control.replace('", one space,', ' ",')
            expected = re.sub(r', one space, (then )?"', r', \1" ', expected)
            self.assertNotEqual(expected, control)
            self.assertEqual(generate.writing_prompt(task, literal=True), expected)

    def test_quote_only_the_named_words(self):
        request = {"id": "example", "task": "Print open or full.", "words": ["open", "full"]}
        self.assertEqual(generate.writing_prompt(request, True),
                         generate.INSTRUCTION + 'Print "open" or "full".')
        self.assertEqual(generate.writing_prompt(request), generate.INSTRUCTION + request["task"])
        for text in ("Print full.", "Print open or full when full."):
            with self.assertRaises(ValueError):
                generate.writing_prompt(dict(request, task=text), True)

    def test_distinct_programs(self):
        seen = set()
        for filename in ("train", "text-train", "read-train", "labels-reading", "labels-writing", "spacing-writing"):
            for row in json.loads((HERE / (filename + ".json")).read_bytes()):
                key = row["source"].strip()
                self.assertNotIn(key, seen, filename)
                seen.add(key)
                if filename in ("labels-writing", "spacing-writing"):
                    self.assertEqual(len(row["cases"]), 5)
                    self.assertEqual(len({tuple(args) for args, _ in row["cases"]}), 5)


if __name__ == "__main__":
    unittest.main()
