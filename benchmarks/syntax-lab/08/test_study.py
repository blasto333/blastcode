"""Offline integrity and reporting checks, including the reserved family."""
import json
from pathlib import Path
import re
import unittest

import conditions
import measure
import study
import summarize


class Protocol(unittest.TestCase):
    def test_freeze(self):
        study.verify()
        for stage, counts in (("primary", (32, 32, 32)), ("repeat", (6, 17, 17))):
            pairs = list(study.pairs(stage))
            self.assertEqual(counts, tuple(sum(k == skill for k, _, _ in pairs) for skill in study.LIMIT))
            self.assertEqual(len(pairs), len({(k, name) for k, name, _ in pairs}))
            for skill, name, task in pairs:
                with self.subTest(stage=stage, name=name, skill=skill):
                    original = task["source"]
                    wrapped = conditions.convert(original, "bare", "paren")
                    # Independent check for these fixtures only. Conditions do
                    # not contain literal braces or multiline expressions.
                    self.assertEqual(wrapped, re.sub(r"\bif ([^{}\n]+?) \{", r"if (\1) {", original))
                    for code, wrong in ((original, "paren"), (wrapped, "bare")):
                        self.assertRaises(ValueError, conditions.spans, code, wrong)
                    for arm, code in zip(study.ARMS, (original, wrapped)):
                        messages = study.request(task, skill, arm)["messages"]
                        self.assertEqual([m["role"] for m in messages], ["system", "user"])
                        prompt = messages[1]["content"]
                        if skill == "write":
                            self.assertIn(task["task"], prompt)
                            self.assertNotIn(code.strip(), prompt)
                        elif skill == "repair":
                            before, header, after = study.damage(task, arm)
                            self.assertEqual(before + header + after, code)
                            self.assertNotIn("if ", after)
                            self.assertEqual(prompt, task["task"] + "\n\n" + before + study.MARKER + after)
                        else:
                            self.assertTrue(prompt.startswith(code))

    def test_nested(self):
        task = next(t for skill, name, t in study.pairs("primary")
                    if skill == "repair" and name == "header-writing/laundry")
        for arm, header in zip(study.ARMS, ("if minutes == 0", "if (minutes == 0)")):
            self.assertEqual(study.damage(task, arm)[1], header)

    def test_missing_and_duplicate(self):
        text = "\n".join(json.dumps(dict(key=k, request_sha256=study.digest(p)))
                         for k, p in study.requests("primary") if k[0] == "read")
        self.assertEqual(len(measure.checked("primary", "read", text)), 64)
        for data in [text.split("\n", 1)[1], text + "\n" + text, text.replace("bare", "paren")]:
            self.assertRaises(ValueError, measure.checked, "primary", "read", data)


class Reporting(unittest.TestCase):
    def test_matched_pairs(self):
        rows = {i: ({"ok": left}, {"ok": right}) for i, (left, right) in
                enumerate([(1, 1), (0, 1), (0, 0), (1, 0), (0, 1)])}
        self.assertEqual(summarize.compare(rows, "ok"),
                         dict(both=1, neither=1, gains=[1, 4], losses=[3], exact_two_sided_p=1))
        self.assertEqual(summarize.exact_p(0, 0), 1)
        self.assertEqual(summarize.exact_p(6, 0), 0.03125)
        self.assertEqual(summarize.wilson(16, 32), [0.3363, 0.6637])

    def test_saved_counts(self):
        root = Path(__file__).resolve().parent
        results = json.loads((root / "results.json").read_bytes())
        skills = [skill for skill in study.LIMIT if skill in results]
        self.assertEqual(summarize.aggregate("primary", root / "primary", skills), results)
