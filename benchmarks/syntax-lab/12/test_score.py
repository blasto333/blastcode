"""Offline tests for exact comparisons, immutable repairs and paired accounting."""
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from infer import requests
from plan import ARMS, exercises, sha, variants, verify
from score import answers, behavior, code, inspect_answer, pairs, repair, wilson


class ScoringTests(unittest.TestCase):
    def test_read(self):
        rec = dict(skill="read", id="task", arm="suffix", finish="stop")
        for answer in (" OK! ", " OK! \n", " OK! \n\n", "OK!", "```\n OK! \n```"):
            rec["text"] = answer
            result, source = inspect_answer(rec, {"expected": " OK! "})
            self.assertIsNone(source)
            self.assertEqual(result["success"], answer in (" OK! ", " OK! \n"))
        rec.update(text=" OK! ", finish="length")
        self.assertFalse(inspect_answer(rec, {"expected": " OK! "})[0]["success"])

    def test_repairs(self):
        for skill, key, _, row, _ in exercises():
            if skill != "repair":
                continue
            for arm, full in variants(row["source"]).items():
                with self.subTest(key=key, arm=arm):
                    header, rest = full.split("\n", 1)
                    line = code("```blasto\n" + header + "\n```\n")
                    self.assertEqual(repair(row, arm, line), (full, True))
                    changed = line.replace("->", "  ->")
                    self.assertEqual(repair(row, arm, changed), (changed + "\n" + rest, False))
                    for bad in (line + "\n", line + " 0 }", line.replace("fn ", "fn"),
                                line.replace(row["helper"], "renamed"),
                                line.replace("->", "- >"), line + " // test",
                                line.replace("!pure", "").removeprefix("pure ")):
                        self.assertEqual(repair(row, arm, bad), (None, False))

    def test_prompt_boundaries(self):
        plan = verify()
        for ((skill, key, arm), body), task in zip(requests(plan),
                (t for t in exercises() for _ in ARMS), strict=True):
            row = task[3]
            payload = json.loads(body)
            self.assertEqual(set(payload), {"model", "temperature", "seed", "max_tokens",
                                            "cache_prompt", "messages"})
            system, user = payload["messages"]
            self.assertEqual([system["role"], user["role"]], ["system", "user"])
            self.assertEqual(system["content"], plan["system"][skill][arm])
            text = user["content"]
            if skill == "read":
                self.assertTrue(text.startswith(variants(row["source"])[arm]))
                self.assertTrue(text.endswith("\nOutput:"))
            elif skill == "write":
                self.assertEqual(text, row["task"].replace("!pure helper", "pure helper"))
            else:
                self.assertEqual(text.splitlines()[-1],
                                 row["source"].splitlines()[0].replace(" !pure", ""))
                self.assertEqual(len(text.splitlines()), 2)
            if skill != "read":
                self.assertNotIn(row["source"].strip(), body.replace("\\n", "\n"))

    def test_request_identity(self):
        plan = verify()
        records = [dict(skill=s, id=k, arm=a, request_sha256=sha(b), prompt=2, completion=1)
                   for (s, k, a), b in requests(plan)]
        self.assertEqual(len(list(answers(plan, records))), 192)
        for bad in (records[:-1], records + records[:1], records[::-1],
                    [dict(records[0], request_sha256="")] + records[1:]):
            with self.assertRaises(ValueError):
                list(answers(plan, bad))

    def test_distinct_build_and_output(self):
        passed = dict(returncode=0, stdout="5\n", stderr="")
        run = dict(source_sha256=sha("source"), check=0, native_build=0, wasi_build=0,
                   native=[passed], wasi=[passed])
        self.assertTrue(behavior(run, "source", [[[], "5"]])["all_outputs"])
        for change in [dict(stderr="warning"), dict(stdout="5"), dict(returncode=1)]:
            report = behavior(dict(run, wasi=[dict(passed, **change)]), "source", [[[], "5"]])
            self.assertTrue(report["built"])
            self.assertFalse(report["all_outputs"])
            self.assertTrue(report["target_difference"])
        failed = dict(source_sha256=sha("source"), check=1)
        self.assertFalse(behavior(failed, "source", [[[], "5"]])["built"])
        with self.assertRaises(ValueError):
            behavior(run, "tampered", [[[], "5"]])

    def test_direction(self):
        rows = [dict(id=k, arm=arm, ok=ok) for k, flags in
                enumerate([(0, 1), (1, 0), (1, 1), (0, 0), (0, 1)])
                for arm, ok in zip(ARMS, flags)]
        self.assertEqual(pairs(rows, "ok"),
                         dict(gains=[0, 4], losses=[1], both=1, neither=1, net=1))
        self.assertEqual(wilson(32, 32), [0.8928, 1.0])


if __name__ == "__main__":
    unittest.main()
