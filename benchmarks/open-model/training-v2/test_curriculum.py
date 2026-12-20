"""Check the offline practice bank and the separate, owner-selected teacher prompts."""
import base64
from contextlib import redirect_stdout
from io import StringIO
import json
import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import compose
import curriculum as c
import verify_teacher as teacher


class PracticeBank(unittest.TestCase):
    def test_checked_in_sources_match_offline_rules(self):
        self.assertEqual((HERE / "composed.json").read_bytes(), compose.render().encode())
        rows = list(compose.programs())
        self.assertEqual(len(rows), 320)
        self.assertEqual(len({teacher.diversity.shape(r["source"]) for r in rows}), 320)
        self.assertTrue({r["id"] for r in rows}.isdisjoint(c.LESSONS))
        self.assertTrue({c.combine(activity, step)["task"] for activity in c.AMOUNTS + c.ACTIVITIES
                         for step in compose.ADJUSTMENTS}.isdisjoint(
            {l["task"] for l in c.LESSONS.values()}))
        with self.assertRaises(ValueError):
            teacher.prepare(rows[0]["id"], rows[0]["source"].split("\n\nfunction main")[0])

    def test_independent_inputs_and_answers(self):
        keys = set(c.LESSONS) - {r["id"] for r in c.BASE}
        self.assertEqual(len(keys), 320)
        for activity in c.AMOUNTS + c.ACTIVITIES:
            for step in c.TEACHER_STEPS:
                row = c.combine(activity, step)
                keys.remove(row["id"])
                self.assertEqual(c.LESSONS[row["id"]], row)
                params = ", ".join(f"{v}: u32" for v in (*activity[1], step[1]))
                self.assertEqual(row["header"], f"function {row['id']}({params}): u32 {{")
                self.assertEqual(len(row["cases"]), 15)
                self.assertEqual(len({tuple(a) for a, _ in row["cases"]}), 15)
                for args, out in row["cases"]:
                    self.assertTrue(all(type(v) is int and 0 <= v <= 20 for v in args))
                    self.assertTrue(type(out) is int and 0 <= out < 2**32)
        self.assertFalse(keys)


class Planning(unittest.TestCase):
    def setUp(self):
        self.folder = Path(self.enterContext(TemporaryDirectory()))
        self.keys = list(c.LESSONS)
        self.enterContext(patch.object(c, "GENERATED", self.folder))
        self.enterContext(patch.object(teacher, "GENERATED", self.folder))
        self.enterContext(patch.dict(os.environ, {
            "GITHUB_OUTPUT": str(self.folder / "out"),
            "GITHUB_STEP_SUMMARY": str(self.folder / "summary"),
        }, clear=True))
        self.enterContext(redirect_stdout(StringIO()))

    def test_preview_has_no_tests_or_answers_and_counts_calls(self):
        path = self.folder / "prompts"
        with patch.object(sys, "argv", ["curriculum", "--count", "8", "--out", str(path)]):
            c.main()
            with self.assertRaises(FileExistsError):
                c.main()
        rows = json.loads(path.read_bytes())
        self.assertEqual(len(rows), 8)
        for row in rows:
            self.assertEqual(set(row), {"id", "task", "header"})
            self.assertEqual(row, {k: c.LESSONS[row["id"]][k] for k in row})
        self.assertEqual((self.folder / "out").read_text(), "selected=8\n")
        self.assertIn("Maximum one paid request", (self.folder / "summary").read_text())

    def test_skip_saved_wrap_and_exhaust(self):
        for key in self.keys[1:-2]:
            (self.folder / (key + ".json")).touch()
        rows, count = c.plan(8, len(self.keys) - 1, self.folder)
        self.assertEqual(count, 3)
        self.assertEqual([r["id"] for r in rows], [self.keys[-1], self.keys[0], self.keys[-2]])
        for row in rows:
            (self.folder / (row["id"] + ".json")).touch()
        self.assertEqual(c.plan(8, 0, self.folder), ([], 0))
        path = self.folder / "prompts"
        with patch.object(sys, "argv", ["curriculum", "--out", str(path)]):
            c.main()
        self.assertEqual(json.loads(path.read_bytes()), [])
        self.assertEqual((self.folder / "out").read_text(), "selected=0\n")
        self.assertIn("No model request", (self.folder / "summary").read_text())

    def test_invalid_inputs(self):
        for n in (0, 2, 9, 16, 32, True, "8"):
            with self.assertRaises(ValueError):
                c.plan(n)
        for start in (-1, len(self.keys), 1.0, False):
            with self.assertRaises(ValueError):
                c.plan(1, start)

    def test_only_pass_checked_helpers_to_writer(self):
        # Mock the SDK. Distinct structures exercise the real shape and transfer filters.
        plans, _ = c.plan(8, 8, self.folder)
        items = [{"id": r["id"], "source": r["header"] + "\n    return " + "1 + " * (n + 5) + "0;\n}"}
                 for n, r in enumerate(plans)]
        os.environ.update(LESSON_START="8", LESSON_COUNT="8")
        with patch.object(teacher, "isolated", return_value=True) as sdk, \
                patch.object(sys, "argv", ["verify_teacher", __file__]):
            for bad in (items[:7], items[1:], items + items[:1], items[::-1]):
                os.environ["BATCH"] = encode({"programs": bad})
                with self.assertRaises(ValueError):
                    teacher.main()
            sdk.assert_not_called()
            os.environ["BATCH"] = encode({"programs": items})
            teacher.main()
            payload = (self.folder / "out").read_text().strip().split("=", 1)[1]
            self.assertEqual(teacher.decode(payload), {"verified": items})
            rows = teacher.validate_verified(payload)
            self.assertEqual([r["id"] for r in rows], [r["id"] for r in items])
            self.assertTrue(all(len(row["cases"]) == 15 for row in rows))
            self.assertEqual(sdk.call_count, 8)


def encode(data):
    return base64.b64encode(json.dumps(data).encode()).decode()


if __name__ == "__main__":
    unittest.main()
