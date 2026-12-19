"""Offline audit checks using only in-memory evidence."""
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import report


class Audit(unittest.TestCase):
    def setUp(self):
        tasks = {t["id"]: t for t in json.loads((report.HERE / "tasks.json").read_bytes())}

        def replay(row):
            # Synthetic observations, never compile or run a reference or answer.
            correct = row["skill"] != "broken"
            output = "".join(f"{n}\n" for _, n in tasks[row["id"]]["cases"]) if correct else "wrong\n"
            targets = {"native": dict(build_status=0, status=0, stdout=output)}
            if row["profile"] == "blasto":
                targets["wasi"] = targets["native"].copy()
            return dict({k: row[k] for k in report.IDENTITY}, finish="stop",
                        source_sha256=report.infer.digest(row["text"].encode()),
                        header_match=True, eligible=True, reason=None, targets=targets, built=True,
                        passed=5 if correct else 0, behavior=correct, disagreement=False)

        self.controls = [replay(r) for r in report.execute.controls(tasks)]
        self.records, self.runs, self.reviews = [], {}, {}
        for model, requests in report.infer.verify()["requests"].items():
            for pin in requests:
                task = tasks[pin["id"]]
                read = pin["skill"] == "read"
                text = str(task["cases"][3][1]) if read else task["source"][pin["profile"]]
                row = dict(model=model, **pin, text=text, finish="stop", prompt_tokens=23, completion_tokens=7)
                self.records.append(row)
                if not read:
                    name = report.key(row)
                    run = self.runs[name] = replay(row)
                    self.reviews[name] = dict(source_sha256=run["source_sha256"], follows=True, reason="")

    def audit(self):
        return report.audit(self.records, self.controls, list(self.runs.values()), self.reviews)

    def test_exact_read_structural_write_and_distinct_repair_outcomes(self):
        self.records[0]["text"] += "\n"
        self.records[1]["finish"] = "length"
        self.reviews["qwen05/blasto/beads/write"].update(follows=False, reason="Extra helper")
        repair = next(r for r in self.records if report.key(r) == "qwen05/python/beads/repair")
        repair["text"] += " "
        name = report.key(repair)
        digest = report.infer.digest(repair["text"].encode())
        self.runs[name]["source_sha256"] = self.reviews[name]["source_sha256"] = digest
        repair["text"] = "```python\n" + repair["text"] + "\n```\n"
        data = self.audit()
        self.assertEqual((data["attempts"], data["controls"], data["runs"]), (432, 48, 288))
        model = data["models"]["qwen05"]
        self.assertEqual(model["blasto"]["read"]["failures"], {"output": 1})
        self.assertEqual(model["python"]["read"]["failures"], {"unfinished": 1})
        self.assertEqual(model["rust"]["read"]["gained"], ["beads"])
        write = model["blasto"]["write"]
        self.assertEqual((write["correct"], write["failed"], write["behavior"]), (7, 1, 8))
        self.assertEqual((write["prompt_tokens"], write["completion_tokens"]), (8 * 23, 8 * 7))
        repair = model["python"]["repair"]
        self.assertEqual((repair["correct"], repair["behavior"], repair["lost"]), (7, 8, ["beads"]))

    def test_one_bad_target_and_an_extra_output_are_visible(self):
        run = self.runs["qwen05/blasto/beads/write"]
        target = run["targets"]["wasi"]
        target["stdout"] = "wrong\n" + target["stdout"].partition("\n")[2]
        with self.assertRaises(ValueError):
            self.audit()
        run.update(disagreement=True, passed=4, behavior=False)
        score = self.audit()["models"]["qwen05"]["blasto"]["write"]
        self.assertEqual((score["disagreement"], score["passed"], score["cases"]), (["beads"], 39, 40))
        target["stdout"] = run["targets"]["native"]["stdout"] + "extra\n"
        run.update(passed=5)
        self.assertEqual(self.audit()["models"]["qwen05"]["blasto"]["write"]["correct"], 7)

    def test_crash_on_one_target_gives_no_input_credit(self):
        run = self.runs["qwen05/blasto/beads/write"]
        run["targets"]["wasi"]["status"] = 1
        run.update(disagreement=True, passed=0, behavior=False)
        score = self.audit()["models"]["qwen05"]["blasto"]["write"]
        self.assertEqual(score["failures"], {"runtime": 1})
        self.assertEqual(score["passed"], 35)

    def test_reject_stale_or_inconsistent_evidence(self):
        name = "qwen05/blasto/beads/write"
        for row, field, bad in [
            (self.records[0], "sha256", "changed"),
            (self.records[0], "prompt_tokens", True),
            (self.records[0], "completion_tokens", 33),
            (self.controls[1], "behavior", True),
            (self.runs[name], "targets", {}),
            (self.runs[name], "built", False),
            (self.reviews[name], "source_sha256", "changed"),
            (self.reviews[name], "follows", None),
        ]:
            with self.subTest(field=field):
                old, row[field] = row[field], bad
                with self.assertRaises(ValueError):
                    self.audit()
                row[field] = old

    def test_reject_missing_duplicate_or_out_of_order_rows(self):
        runs = list(self.runs.values())
        for rows in (self.records[:-1], self.records[::-1], self.records + self.records[:1]):
            with self.assertRaises(ValueError):
                report.audit(rows, self.controls, runs, self.reviews)
        with self.assertRaises(ValueError):
            report.audit(self.records, self.controls, runs + runs[:1], self.reviews)
        with self.assertRaises(ValueError):
            report.audit(self.records, self.controls, runs, {})
        with self.assertRaises(ValueError):
            json.loads('{"follows": true, "follows": false}', object_pairs_hook=report.unique)


if __name__ == "__main__":
    unittest.main()
