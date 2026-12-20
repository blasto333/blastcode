"""Exercise project summaries with synthetic scores and inert filename replies."""
from copy import deepcopy
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import summary


def attempt(skill="read", **changes):
    build = skill == "build"
    entry = "" if build else "main.blasto"
    compiled = changes.get("compiled", None if skill == "read" else True)
    return dict(model="tiny", size="small", skill=skill, mode="none" if build else "files",
                located=None if build else True, entry=entry, selection=entry, correct=True,
                compiled=compiled, finish="stop", elapsed_ms=100, context_ms=0 if build else 4,
                verify_ms=8 if compiled is not None else 0, native_ms=1 if compiled else None,
                wasi_ms=4 if compiled else None, prompt_tokens=30, completion_tokens=10) | changes


def table(markdown, heading):
    section = markdown.split("### By " + heading + "\n", 1)[1].split("\n### ", 1)[0]
    rows = [line.strip("|").strip().split(" | ") for line in section.splitlines()
            if line.startswith("| ") and line.strip(" |-:")]
    return rows[1:]  # Skip the column names.


class Summary(unittest.TestCase):
    def test_formatting_miss_is_diagnostic_only(self):
        rows = [attempt(), attempt(selection="See ./main.blasto.", located=False,
                                   correct=False, finish="selection")]
        original = deepcopy(rows)
        output = summary.report(rows)
        self.assertEqual(rows, original)
        for group in ("model and skill", "skill and mode", "skill and size"):
            self.assertEqual(table(output, group)[0][2:],
                             ["2", "1/2", "2/2", "1/2", "—", "1/2", "80",
                              "4.0", "100.0", "0.0", "—", "—"])

    def test_only_unambiguous_basename_mentions_count(self):
        hits = ("main.blasto", "`main.blasto`", "main.blasto\nmain.blasto", "File: ./main.blasto.")
        misses = ("", "MAIN.blasto", "notmain.blasto", "bad-main.blasto", "x.main.blasto",
                  "main.blasto.old", "main.blasto and old.blasto")
        for text in hits + misses:
            with self.subTest(text=text):
                row = attempt(selection=text, located=False, correct=False, finish="length",
                              text="main.blasto")
                result = table(summary.report([row]), "model and skill")[0]
                self.assertEqual(result[3:8], ["0/1", "1/1" if text in hits else "0/1",
                                               "0/1", "—", "1/1"])

    def test_mixed_groups_and_conditional_compile_counts(self):
        rows = [
            attempt(), attempt("build"), attempt("build", size="medium", compiled=False, correct=False),
            attempt("build", size="large", compiled=None, correct=False, finish="length"),
            attempt("repair"), attempt("repair", size="large", mode="cli", correct=False, compiled=False),
            attempt("repair", model="other", size="medium", mode="saved", located=False,
                    selection="wrong.blasto", compiled=None, correct=False, finish="selection"),
            attempt("repair", model="other", size="medium", correct=False, prompt_tokens=50, elapsed_ms=300),
        ]
        output = summary.report(rows)
        self.assertEqual(output, summary.report(rows[::-1]))
        models = table(output, "model and skill")
        self.assertEqual(len(models), 4)
        self.assertIn(["tiny", "read", "1", "1/1", "1/1", "1/1", "—", "0/1"],
                      [r[:8] for r in models])
        self.assertIn(["tiny", "repair", "2", "2/2", "2/2", "1/2", "1/2", "0/2"],
                      [r[:8] for r in models])
        # Uncompiled and skipped builds count toward behavior. Only programs that ran have times.
        self.assertIn(["build", "none", "3", "—", "—", "1/3", "1/2", "1/3", "120",
                       "0", "100", "8", "1", "4"], table(output, "skill and mode"))
        self.assertIn(["repair", "files", "2", "2/2", "2/2", "1/2", "2/2", "0/2",
                       "100", "4.0", "200.0"], [r[:11] for r in table(output, "skill and mode")])
        self.assertIn(["repair", "medium", "2", "1/2", "1/2", "0/2", "1/1", "1/2"],
                      [r[:8] for r in table(output, "skill and size")])

    def test_model_stays_in_one_cell_and_prompts_stay_private(self):
        row = attempt(model="tiny |\n## forged <img>", entry="hidden-entry.blasto",
                      selection="hidden-entry.blasto", text="private-reply", prompt="private-prompt")
        output = summary.report([row])
        for fragment in ("\n## forged", "<img>", "hidden-entry", "private-reply", "private-prompt"):
            self.assertNotIn(fragment, output)
        self.assertEqual(len(table(output, "model and skill")[0]), 14)

    def test_invalid_rows(self):
        for rows in ([], [attempt(entry="../main.blasto")], [attempt(selection=1)],
                     [attempt("build", selection="main.blasto")], [attempt("build", entry="main.blasto")],
                     [attempt(correct=1)], [attempt(elapsed_ms=-1)]):
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                summary.report(rows)


if __name__ == "__main__":
    unittest.main()
