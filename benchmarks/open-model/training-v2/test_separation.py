"""Offline overlap audit. Keep evaluation programs away from the teacher and training export."""
from pathlib import Path
import json
import sys
import unittest
from unittest.mock import Mock

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import diversity
import export_pool
import verify_teacher

sys.path.insert(0, str(HERE.parent))
import train


class Separation(unittest.TestCase):
    def test_focused_training_pairs_use_the_frozen_public_guide(self):
        rows = json.loads((HERE.parent / "focus-train.json").read_bytes())
        pairs = list(train.focus_pairs(rows))
        self.assertEqual(len(pairs), 576)
        guide = (HERE.parent / "evaluation/reading.txt").read_bytes().decode()
        self.assertIn("function main(", guide)
        for system, prompt, answer in pairs:
            self.assertEqual(system, {"role": "system", "content": guide})
            self.assertIn("function main(", prompt["content"])
            self.assertEqual(answer["role"], "assistant")

    def test_focused_token_budget_keeps_answers_complete(self):
        def encode(width, focus):
            tokenizer = Mock()
            tokenizer.apply_chat_template.side_effect = [[1, 2], [1, 2] + [3] * (width - 2)]
            return train.encode_pair(tokenizer, ["prompt", "answer"], focus=focus)
        for focus, limit in ((True, 320), (False, 256)):
            tokens, labels = encode(limit, focus)
            self.assertEqual(labels, [-100, -100] + tokens[2:])
            with self.assertRaises(ValueError):
                encode(limit + 1, focus)
            with self.assertRaises(ValueError):
                encode(2, focus)

    def test_existing_reference_sources_do_not_appear_in_training(self):
        references = set()
        for pattern in ("evaluation/*.json", "*reading.json", "*writing.json", "text-transfer.json",
                        "fresh-reading-v2/reading.json", "fresh-writing-v2/tasks.json"):
            for path in HERE.parent.glob(pattern):
                for row in json.loads(path.read_bytes()):
                    if "source" in row:
                        references.add(row["source"].strip())
        self.assertGreater(len(references), 100)
        for entry in export_pool.records():
            self.assertFalse(entry["row"]["source"].strip() in references, entry["row"]["id"])

    def test_lines_and_project_references_are_separate(self):
        # These files score model replies. Never expand the training allowlist
        # to include a reference, even with new names or different constants.
        root = HERE.parent
        projects = root / "project-tasks"
        references = []
        for skill, expected in (("read", 24), ("write", 12)):
            rows = json.loads((root / "lines" / f"{skill}.json").read_bytes())
            self.assertEqual(len(rows), expected)
            references.extend(rows)

        builds = sorted((projects / "build").glob("*.json"))
        fixtures = sorted((projects / "fixtures").rglob("*.blasto"))
        self.assertEqual((len(builds), len(fixtures)), (3, 17))
        references.extend(json.loads(p.read_bytes()) for p in builds)
        references.extend({"source": p.read_text(encoding="utf-8")} for p in fixtures)

        # Include the corrected projects as well as their deliberately broken inputs.
        for size in ("small", "medium", "large"):
            spec = json.loads((projects / "fixtures" / f"{size}.json").read_bytes())
            original = (projects / "fixtures" / size / spec["entry"]).read_text(encoding="utf-8")
            self.assertEqual(original.count(spec["before"]), 1)
            references.append({"source": original.replace(spec["before"], spec["after"]),
                               "task": spec["repair_task"]})
            references.append({"source": original, "task": spec["read_task"]})

        shapes = {diversity.shape(r["source"]) for r in references}
        prompts = {r["task"].strip() for r in references if r.get("task")}
        questions = json.loads((root / "lines" / "find.json").read_bytes())
        self.assertEqual(len(questions), 24)
        prompts.update(question.strip() for question in questions.values())
        ids = {r["id"] for r in references if r.get("id")}
        for lesson in verify_teacher.LESSONS.values():
            self.assertNotIn(lesson["task"].strip(), prompts)
            self.assertNotIn(lesson["id"], ids)
        for item in export_pool.records():
            row = item["row"]
            self.assertNotIn(row["id"], ids)
            self.assertNotIn(row["task"].strip(), prompts, row["id"])
            self.assertFalse(diversity.shape(row["source"]) in shapes, row["id"])

    def test_public_exercises_stay_out_of_the_export_and_teacher_lessons(self):
        public = json.loads((HERE / "external/exercism.json").read_bytes())
        self.assertEqual(sum(len(row["cases"]) for row in public), 22)
        rows = [record["row"] for record in export_pool.records()]
        for field in ("id", "task", "source"):
            values = {row[field].strip() for row in public}
            self.assertTrue(values.isdisjoint(row[field].strip() for row in rows))
            if field != "source":
                self.assertTrue(values.isdisjoint(row[field] for row in verify_teacher.LESSONS.values()))

    def test_lesson_inputs_and_independently_computed_answers(self):
        answers = {
            "train_pencils": lambda n, capacity: 0 if not capacity else len(range(0, n, capacity)),
            "train_bus": lambda minute: next(t for t in range(0, 61, 15) if t >= minute) - minute,
            "train_shelf": lambda books, gifts: min(gifts, max(0, 20 - books)),
            "train_tiles": lambda w, h: sum(x in (0, w-1) or y in (0, h-1)
                                            for x in range(w) for y in range(h)),
            "train_clocks": lambda h, m, extra: (60*h + m + extra) % 1440 // 60,
            "train_laps": lambda laps: sum(laps // every for every in (3, 5)),
            "train_books": lambda day, days: sum((day + i) % 7 < 5 for i in range(days)),
            "train_groups": lambda kids, adults: min(kids // 3, adults * 2) * 3,
        }
        lessons = json.loads((HERE / "lessons.json").read_bytes())
        self.assertEqual(len(lessons), len(answers))
        self.assertTrue(answers.keys() <= verify_teacher.LESSONS.keys())
        for lesson in lessons:
            key, cases = lesson["id"], lesson["cases"]
            self.assertGreaterEqual(len(cases), 5)
            self.assertEqual(len({tuple(args) for args, _ in cases}), len(cases))
            for args, want in cases:
                self.assertTrue(all(type(v) is int and 0 <= v < 2**32 for v in [*args, want]))
                self.assertEqual(answers[key](*args), want)


if __name__ == "__main__":
    unittest.main()
