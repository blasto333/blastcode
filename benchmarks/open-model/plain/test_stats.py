"""Check paired comparisons and scoring using synthetic observations only."""
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import stats
import trial


def row(skill, arm, key, model="a", **fields):
    return dict(skill=skill, arm=arm, id=key, model=model, text="", finish="stop",
                prompt_tokens=10, completion_tokens=2, elapsed_ms=100) | fields


def result(**fields):
    return dict(compiled=True, params=True, names=True, tests=True, disagreement=False,
                passed=5, error=None) | fields


def rejected(error):
    return result(compiled=False, params=False, names=False, tests=False, passed=0, error=error)


class Stats(unittest.TestCase):
    def test_non_loop_comparison_for_both_skills(self):
        rows, runs = [], []
        for skill in ("read", "write"):
            for task in trial.tasks(skill):
                for arm in ("plain", "typed"):
                    if arm == "typed" and task["category"] == "loop":
                        continue
                    r = row(skill, arm, task["id"])
                    rows.append(r)
                    if skill == "read":
                        r["correct"] = arm == "plain"
                    else:
                        first = result() if arm == "plain" else rejected("dialect")
                        runs.append(dict(model="a", arm=arm, id=r["id"], first=first, after=None))
        total = stats.summarize(rows, runs[::-1])["total"]
        for skill in ("read", "write"):
            plain, typed = total[skill]["plain"], total[skill]["typed"]
            self.assertEqual(plain["requests"], 32)
            self.assertEqual(plain["non_loop"]["requests"], 24)
            self.assertNotIn("after", typed)
            scores = typed if skill == "read" else typed["first"]
            self.assertEqual(scores["vs_plain"], dict(paired=24, baseline=24, correct=0, gained=0, lost=24))
        self.assertEqual(total["write"]["typed"]["first"]["errors"], {"dialect": 24})
        self.assertEqual(total["write"]["plain"]["numbers"]["requests"], 8)

    def test_adapter_pairs_and_usage(self):
        rows = [row("read", "plain", "x", model="b", correct=True),
                row("read", "plain", "x", correct=False, finish="length"),
                row("read", "adapter", "x", correct=True, elapsed_ms=400)]
        report = stats.summarize(rows, [])
        total = report["total"]
        self.assertEqual(total["read"]["adapter"]["vs_plain"],
                         dict(paired=1, baseline=0, correct=1, gained=1, lost=0))
        self.assertEqual(report["models"]["a"]["unfinished"], 1)
        self.assertEqual(total["elapsed_ms"], 600)
        self.assertEqual(total["median_ms"], 100)
        self.assertEqual(total["p95_ms"], 400)
        self.assertEqual(total["tokens_per_second"], 10)
        self.assertEqual(total["total_tokens"], 36)
        self.assertEqual(json.loads(json.dumps(report)), report)

    def test_guides_and_compiler_pass(self):
        rows, runs = [], []
        for arm, first, after in (("public", result(), None), ("cards", result(names=False), None),
                                  ("plain", rejected("compile"), result())):
            rows.append(row("write", arm, "x", text='print(" #", n)' if arm == "cards" else "#"))
            runs.append(dict(model="a", arm=arm, id="x", first=first, after=after))
        rows.append(row("write", "plain", "y"))
        runs.append(dict(model="a", arm="plain", id="y", first=result(tests=False), after=None))
        write = stats.summarize(rows, runs)["total"]["write"]
        self.assertEqual(write["cards"]["hash_literal"], 1)
        self.assertEqual(write["cards"]["first"]["behavior"], 1)
        self.assertEqual(write["cards"]["first"]["correct"], 0)
        plain = write["plain"]
        self.assertEqual(plain["hash_literal"], 0)
        self.assertEqual(plain["first"]["vs_public"]["lost"], 1)
        self.assertEqual(plain["after"]["vs_cards"]["gained"], 1)
        self.assertEqual(plain["after"]["passed_cases"], 10)
        self.assertEqual(plain["after"]["failed"], 1)
        self.assertEqual((plain["edits"], plain["fixed"], plain["regressed"]), (1, 1, 0))


if __name__ == "__main__":
    unittest.main()
