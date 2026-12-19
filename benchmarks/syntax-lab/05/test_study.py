"""Check the freeze, prompt isolation and paired accounting without a model."""

import copy
import json
from pathlib import Path
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import study
import summarize


class Study(unittest.TestCase):
    def test_prompts(self):
        requests = study.verify()
        self.assertEqual(len(requests), 188)
        for (left, a), (right, b) in zip(requests[::2], requests[1::2], strict=True):
            self.assertEqual(left.removesuffix("/current"), right.removesuffix("/var"))
            self.assertEqual([m["role"] for m in a["messages"]], ["system", "user"])
            self.assertNotIn("test cost(", a["messages"][0]["content"])
            self.assertEqual(study.pack(a).replace("let mut", "var"), study.pack(b))

    def test_frozen_data(self):
        for skill, item, task in study.tasks():
            if skill == "repair":
                continue
            cases = task.get("cases", [task.get("args"), task.get("expected")])
            self.assertEqual(item["behavior_sha256"], study.sha(study.pack(cases)))
            if "source" in task:
                self.assertEqual(item["source_sha256"], study.sha(task["source"]))
            if skill == "write":
                self.assertEqual(item["params"], task["params"])
                self.assertEqual(item["loop"], bool(task.get("loop")))
                request = study.request(skill, task, "current")
                setup = study.PLAN["prompts"]["write"]
                suffix = setup["suffix"] + (setup["savings"] if item["id"] == "savings" else "")
                self.assertEqual(request["messages"][1]["content"],
                                 study.generate.INSTRUCTION + task["task"] + suffix)

    def test_audit(self):
        rows = [json.loads(line) for line in (HERE / "records.jsonl").read_bytes().splitlines()]
        self.assertEqual(summarize.report(rows), json.loads((HERE / "results.json").read_bytes()))
        with self.assertRaises(ValueError):
            summarize.report(rows[:-1])
        with self.assertRaises(ValueError):
            summarize.report([rows[1], rows[0], *rows[2:]])
        modified = copy.deepcopy(rows)
        proposal = next(row for row in modified if "corrected" in row)
        proposal["score"]["edits"][0]["replace"] = "bad"
        with self.assertRaises(ValueError):
            summarize.report(modified)

    def test_statistics(self):
        self.assertEqual(summarize.sign_test(0, 0), 1)
        self.assertEqual(summarize.sign_test(4, 0), 0.125)
        self.assertEqual(summarize.sign_test(0, 4), 0.125)
        self.assertEqual(summarize.wilson(0, 10), [0, 0.2775])


if __name__ == "__main__":
    unittest.main()
