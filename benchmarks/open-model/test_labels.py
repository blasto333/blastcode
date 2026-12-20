"""Check saved evidence and train/test separation without a model or program execution."""
import json
from pathlib import Path
import re
import tempfile
import unittest

import compose_summary
import archive_prompts
import generate
import labels_records
import labels_summary
import mixed_summary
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

    def test_mixed_runs(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "trials"
            records = HERE / "mixed-records.jsonl"
            with records.open("rb") as stream:
                labels_records.unpack(stream, root, mixed=True)
            self.assertEqual(b"".join(labels_records.pack(root, mixed=True)), records.read_bytes())
            reviews = json.loads((HERE / "mixed-review.json").read_bytes())
            self.assertEqual(mixed_summary.study(root, reviews), json.loads((HERE / "mixed-results.json").read_bytes()))
            self.assertEqual(mixed_summary.study(root, None), dict.fromkeys(reviews))
            with self.assertRaises(ValueError):
                mixed_summary.study(root, {**reviews, "unrelated": True})

    def test_plain_mixed_runs(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "trials"
            records = HERE / "smol-records.jsonl"
            with records.open("rb") as stream:
                labels_records.unpack(stream, root, mixed_plain=True)
            self.assertEqual(b"".join(labels_records.pack(root, mixed_plain=True)), records.read_bytes())
            reviews = json.loads((HERE / "smol-review.json").read_bytes())
            expected = json.loads((HERE / "smol-results.json").read_bytes())
            self.assertEqual(mixed_summary.study(root, reviews, plain=True), expected)
            self.assertEqual(mixed_summary.study(root, None, plain=True), dict.fromkeys(reviews))
            self.assertEqual(set(expected["runs"]), {
                "read-baseline", "read-named", "write-baseline", "write-short",
                "write-baseline-after", "write-short-after",
            })
            with self.assertRaises(ValueError):
                mixed_summary.study(root, reviews, plain=True, model="different-model")

            # Keep required argument types distinct from passing examples.
            source = root / "write-short.json"
            data = source.read_bytes()
            rows = json.loads(data)
            next(r for r in rows if r["compiled"])["params_match"] = "false"
            source.write_bytes(labels_records.encode(rows))
            with self.assertRaises(ValueError):
                mixed_summary.study(root, reviews, plain=True)
            source.write_bytes(data)

            # A copy with no compiler edit must have the original score.
            path = root / "write-short-after.json"
            rows = json.loads(path.read_bytes())
            row = next(r for r in rows if r["id"] not in expected["runs"]["write-short-after"]["edited_ids"])
            row["case_status_disagreement"] = not row.get("case_status_disagreement")
            path.write_bytes(labels_records.encode(rows))
            with self.assertRaises(ValueError):
                mixed_summary.study(root, reviews, plain=True)

    def test_compose_runs(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "trials"
            records = HERE / "compose-records.jsonl"
            with records.open("rb") as stream:
                labels_records.unpack(stream, root, compose=True)
            self.assertEqual(b"".join(labels_records.pack(root, compose=True)), records.read_bytes())
            expected = json.loads((HERE / "compose-results.json").read_bytes())
            self.assertEqual(compose_summary.study(root), expected)
            for name in ("read", "write"):
                first = root / ("read-named" if name == "read" else "write-text")
                adapter = root / (name + "-adapter")
                self.assertEqual((first / "llms.txt").read_bytes(), (adapter / "llms.txt").read_bytes())
                for path in first.glob("*.json"):
                    question = json.loads(path.read_bytes())["prompt_sha256"]
                    self.assertEqual(question, json.loads((adapter / path.name).read_bytes())["prompt_sha256"])
            # No compiler pass or second try is allowed in the recorded answers.
            path = root / "write-adapter" / "ferrysign.json"
            reply = json.loads(path.read_bytes())
            for changes in ({"compiler_edits": []}, {"model": "other"}, {"finish": "length"}):
                path.write_bytes(labels_records.encode(dict(reply, **changes)))
                with self.assertRaises(ValueError):
                    compose_summary.study(root)

    def test_typed_opening_line(self):
        task = {"task": "Give main town (string) then people (u32).",
                "names": ["town", "people"], "params": ["string", "u32"]}
        self.assertEqual(generate.writing_prompt(task, header=True),
                         generate.writing_prompt(task) + "\nStart main with this line:\nfunction main(town: string, people: u32): void {")
        with self.assertRaises(ValueError):
            generate.writing_prompt(dict(task, names=["town"]), header=True)

    def test_input_study(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "trials"
            records = HERE / "header-records.jsonl"
            with records.open("rb") as stream:
                labels_records.unpack(stream, root, inputs=True)
            self.assertEqual(b"".join(labels_records.pack(root, inputs=True)), records.read_bytes())
            reviews = json.loads((HERE / "header-review.json").read_bytes())
            expected = json.loads((HERE / "header-results.json").read_bytes())
            self.assertEqual(mixed_summary.input_study(root, reviews), expected)
            self.assertEqual(mixed_summary.input_study(root, None), dict.fromkeys(reviews))
            with self.assertRaises(ValueError):
                mixed_summary.input_study(root, {})
            path = root / "qwen-header" / "podcast.json"
            reply = json.loads(path.read_bytes())
            original = json.loads((root / "qwen-base" / path.name).read_bytes())
            for changes in ({"prompt_sha256": original["prompt_sha256"]}, {"model": expected["models"]["smol"]},
                            {"compiler_edits": []}):
                path.write_bytes(labels_records.encode(dict(reply, **changes)))
                with self.assertRaises(ValueError):
                    mixed_summary.input_study(root, reviews)

    def test_mixed_manual_review(self):
        tasks = [{"id": "job", "group": "helpers", "helper": "pay"}]
        rows = [{"checked_pass": True, "finish": "stop", "reply_sha256": "abc"}]
        run = {}
        for invalid in ({}, {"job/abc": None}, {"job/abc": 1}, {"job/abc": ""}):
            with self.assertRaises(ValueError):
                mixed_summary.reviewed_writing(tasks, rows, run, {}, invalid)
        mixed_summary.reviewed_writing(tasks, rows, run, {}, {"job/abc": "Helper was never called"})
        self.assertEqual(run["complete"], 0)
        mixed_summary.reviewed_writing(tasks, rows, run, {}, {"job/abc": True})
        self.assertEqual(run["correct_ids"], ["job"])
        rows[0]["finish"] = "length"
        mixed_summary.reviewed_writing(tasks, rows, run, {}, {})
        self.assertEqual(run["complete"], 0)

    def test_mixed_groups(self):
        for kind in ("reading", "writing"):
            tasks = json.loads((HERE / f"mixed-{kind}.json").read_bytes())
            self.assertCountEqual([t["group"] for t in tasks], ["words", "choices", "helpers", "loops"] * 8)
            if kind == "writing":
                for task in tasks:
                    self.assertEqual(bool(task.get("helper")), task["group"] == "helpers")
                    self.assertEqual(bool(task.get("loop")), task["group"] == "loops")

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
        for filename in ("train", "text-train", "read-train", "labels-reading", "labels-writing",
                         "spacing-writing", "mixed-reading", "mixed-writing", "header-writing",
                         "compose-reading", "compose-writing"):
            for row in json.loads((HERE / (filename + ".json")).read_bytes()):
                key = row["source"].strip()
                self.assertNotIn(key, seen, filename)
                seen.add(key)
                if filename == "header-writing":
                    self.assertEqual(len(row["names"]), len(row["params"]))
                    for name, ty in zip(row["names"], row["params"], strict=True):
                        self.assertIn(f"{name} ({ty})", row["task"])
                    line = archive_prompts.writing_prompt(row, header=True).splitlines()[-1]
                    self.assertIn(line, row["source"].splitlines())
                if filename in ("labels-writing", "spacing-writing", "mixed-writing",
                                "header-writing", "compose-writing"):
                    self.assertEqual(len(row["cases"]), 5)
                    self.assertEqual(len({tuple(args) for args, _ in row["cases"]}), 5)


if __name__ == "__main__":
    unittest.main()
