"""Offline checks for prompt isolation, collection guards and paired scoring."""
from contextlib import redirect_stdout
import io
import json
import re
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import collect
import score
import summary

MODEL = next(iter(collect.MODELS))


class StudyTests(unittest.TestCase):
    def test_freeze(self):
        design = collect.design()
        self.assertEqual(design["tasks"], {"read": 32, "write": 32, "repair": 32})
        self.assertEqual(design["requests_per_model"], 288)
        self.assertEqual(len(design["requests_sha256"]), 6)
        self.assertEqual(collect.verify(collect.HERE / "manifest.json"), collect.digest(design))
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "pin.json"
            path.write_text(json.dumps(design))
            with patch.dict(collect.LIMITS, read=65), self.assertRaises(ValueError):
                collect.verify(path)
            with self.assertRaises(ValueError):
                collect.verify_weights(MODEL, path)

    def test_training_separation(self):
        # These local JSON corpora include nested records in several formats.
        def programs(value):
            if isinstance(value, str) and "fn main(" in value:
                yield re.sub(r"[;\s]+", "", value)
            elif isinstance(value, dict):
                yield from programs(list(value.values()))
            elif isinstance(value, list):
                for child in value:
                    yield from programs(child)

        held_out = set()
        for task in collect.tasks():
            held_out.update(programs(task["source"]["current"]))
            if "broken" in task:
                held_out.update(programs(task["broken"]["current"]))
        self.assertEqual(len(held_out), 128)
        root = score.ROOT / "benchmarks/open-model"
        for pattern in ("*train.json", "training-v2/**/*.json"):
            for path in root.glob(pattern):
                with self.subTest(path=path):
                    self.assertTrue(held_out.isdisjoint(programs(json.loads(path.read_bytes()))))

    def test_shared_tasks_and_hidden_answers(self):
        for task in collect.tasks():
            for arm in collect.ARMS:
                with self.subTest(arm=arm, task=task["id"]):
                    body = collect.request(MODEL, arm, task)
                    self.assertEqual(body["max_tokens"], 384 if task["skill"] == "write" else 64)
                    self.assertEqual((body["temperature"], body["seed"]), (0, 42))
                    # Changing the hidden solution and tests cannot affect the prompt.
                    hidden = dict(task)
                    if task["skill"] == "read":
                        hidden["cases"] = [[task["cases"][0][0], "secret"]]
                    else:
                        hidden.update(source={}, cases=[])
                    self.assertEqual(body, collect.request(MODEL, arm, hidden))
                    if task["skill"] == "repair":
                        self.assertIn(task["broken"][arm], body["messages"][1]["content"])
                        self.assertIn(f"line {task['line']} ", body["messages"][1]["content"])

    @patch("collect.http.client.HTTPConnection")
    def test_loopback_and_alias(self, connection):
        body = collect.request(MODEL, "syntax", next(iter(collect.tasks())))
        response = connection.return_value.getresponse.return_value
        response.status = 200
        response.read.return_value = b'{"model":"wrong"}'
        with self.assertRaises(ValueError):
            collect.ask(body, 18437)
        self.assertEqual(connection.call_args.args, ("127.0.0.1", 18437))
        connection.return_value.close.assert_called_once()

    def test_paired_gains_and_losses(self):
        fake = dict(finish_reason="stop", reply="fixture", seconds=0, prompt_tokens=5, completion_tokens=1)
        out = io.StringIO()
        with patch("collect.ask", return_value=fake), redirect_stdout(io.StringIO()):
            collect.collect(MODEL, 18437, "test", out)
        rows = [json.loads(line) for line in out.getvalue().splitlines()]
        gained, lost = [r["id"] for r in rows if r["arm"] == "current" and r["skill"] == "read"][:2]
        for row in rows:
            row.update(dict.fromkeys(summary.metrics(row["skill"]), False))
            row["correct"] = (row["id"], row["arm"]) in ((gained, "syntax"), (lost, "current"))
        report = summary.summarize(reversed(rows), "test")
        read = report["models"][MODEL]["read"]
        self.assertEqual(read["paired"]["current->syntax"]["correct"], dict(gained=[gained], lost=[lost]))
        self.assertEqual(read["totals"]["current"]["prompt_tokens"], 160)
        program = next(r for r in rows if r["skill"] == "write")
        other = [r for r in rows if r != program]
        for mismatch in (dict(behavior=True), dict(prompt_tokens=999999),
                         dict(compiled=True, types=True, names=True, behavior=True)):
            with self.assertRaises(ValueError):
                summary.summarize([dict(program, **mismatch)] + other, "test")
        for invalid in (rows[:-1], rows + rows[:1], [dict(rows[0], prompt_sha256="wrong")] + rows[1:]):
            with self.assertRaises(ValueError):
                summary.summarize(invalid, "test")

    def test_one_line_repairs(self):
        for task in collect.tasks():
            if task["skill"] != "repair":
                continue
            for arm, source in task["source"].items():
                row = dict(skill="repair", arm=arm)
                fix = source.splitlines()[task["line"] - 1]
                self.assertEqual(score.proposal(dict(row, reply=fix + "\n"), task), source)
                for bad in ("", " ", fix + "\nmore", fix + "\u2028more", fix + "\n\n"):
                    self.assertIsNone(score.proposal(dict(row, reply=bad), task))

    @patch("score.ProcessPoolExecutor")
    def test_review_gate(self, pool):
        jobs = pool.return_value.__enter__.return_value.map
        task = next(t for t in collect.tasks() if t["skill"] == "write")
        source, code = task["source"]["syntax"], task["source"]["current"]
        row = dict(skill="write", id=task["id"], finish_reason="stop",
                   review_sha256=collect.digest([source, code]))
        score.evaluate([(row, source, code)], set(), 1)
        self.assertEqual(row["error"], "unreviewed")
        self.assertFalse(row["correct"])
        if jobs.called:
            self.assertFalse(jobs.call_args.args[1])


if __name__ == "__main__":
    unittest.main()
