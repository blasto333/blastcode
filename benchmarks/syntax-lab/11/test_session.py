"""Audit guardrails without executing saved answers or calling a model."""
from pathlib import Path
from subprocess import CompletedProcess
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from evaluate import complete, matches
from infer import jobs
from measure import check, restored_word
from study import ARMS, INDEX, cases, source, vectors
from summarize import paired


class Checks(unittest.TestCase):
    def test_inventory(self):
        work = list(jobs())
        self.assertEqual(len(set(key for key, _ in work)), 132)
        for (skill, _, _), request in work:
            self.assertEqual([m["role"] for m in request["messages"]], ["system", "user"])
            self.assertEqual(request["max_tokens"], 64 if skill == "reading" else 384)
            self.assertNotIn("test cost", request["messages"][0]["content"])
        groups = cases()
        self.assertEqual(len(INDEX), 17)
        for name, answer in INDEX.items():
            self.assertNotEqual(answer, groups["reading"][name][1]["expected"])
        for skill, count in (("writing", 47), ("repair", 55)):
            self.assertEqual(sum(len(vectors(t)) for _, t in groups[skill].values()), count)

    def test_repair(self):
        for _, task in cases()["repair"].values():
            for arm, other in (ARMS, ARMS[::-1]):
                program = source(task, arm)
                damaged = source(task, arm, True)
                self.assertEqual(damaged.count("??"), 1)
                self.assertTrue(restored_word(program, program, arm) == arm)
                self.assertTrue(restored_word(damaged.replace("??", " " + arm).rstrip("\n"), program, arm) == arm)
                for bad in (damaged, damaged.replace("??", other), program + "\n",
                            program.replace("print(", "print(0, "), program + "test 2 == 3\n"):
                    self.assertNotEqual(restored_word(bad, program, arm), arm)

    def test_limits(self):
        for status in (124, 125):
            result = check(CompletedProcess([], status, b"", b"limit"))
            self.assertFalse(result["ok"])

    def test_reading(self):
        self.assertTrue(matches("a\nb\n", "a\nb"))
        self.assertFalse(matches("a\nb\n\n", "a\nb"))
        self.assertFalse(matches("a\nb ", "a\nb"))

    def test_writing(self):
        good = dict(built=True, outputs=True, signature=True, tests=True)
        self.assertTrue(complete(good, True))
        self.assertFalse(complete(good, False))
        for key in good:
            self.assertFalse(complete({**good, key: False}, True))

    def test_paired(self):
        rows = {str(i): {"in": i < 2, "of": i == 1 or 2 <= i < 5} for i in range(6)}
        counts = paired(rows, bool)
        self.assertEqual(counts["gains"], ["2", "3", "4"])
        self.assertEqual(counts["losses"], ["0"])
        self.assertEqual(counts["sign_p"], 0.625)


if __name__ == "__main__":
    unittest.main()
