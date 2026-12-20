"""Offline integrity checks. No compilers, model execution or network required."""
from collections import Counter
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import collect
from holdout import fixture, tasks
import measure


class Study(unittest.TestCase):
    def test_protocol(self):
        self.assertEqual(collect.verify(), "ebbeb218265bb48eef6a2ae43bb93752dbb696b89f1c3dca37d0d12a02b2461c")
        self.assertEqual(Counter(t["skill"] for t in tasks()), dict(read=8, write=8, repair=8))
        self.assertEqual(len({t["id"] for t in tasks()}), 24)
        self.assertEqual(len(collect.server.MODELS), 6)
        for model in collect.server.MODELS:
            requests = list(collect.trials(model))
            self.assertEqual(len(requests), 48)
            for i in range(0, len(requests), 2):
                task, first, a = requests[i]
                other, second, b = requests[i+1]
                self.assertEqual(task, other)
                self.assertNotEqual(first, second)
                self.assertEqual(a["max_tokens"], b["max_tokens"])
                self.assertEqual(a["max_tokens"], collect.LIMITS[task["skill"]])
                self.assertEqual(fixture(task, first)["cases"], fixture(task, second)["cases"])
                if task["skill"] == "write":
                    self.assertNotIn(fixture(task, first)["code"], a["messages"][1]["content"])
                elif task["skill"] == "repair":
                    self.assertIn(fixture(task, first)["bug"], a["messages"][1]["content"])
                    self.assertNotIn(fixture(task, first)["code"], a["messages"][1]["content"])

    def test_local_only_no_ci(self):
        for example, control in [(False, False), (True, False), (False, True)]:
            with patch.dict(collect.os.environ, {"CI": "true"}), patch.object(collect.server, "running") as launch:
                with self.assertRaises(RuntimeError):
                    collect.collect("qwen05", Path("unreachable"), example, control)
                launch.assert_not_called()

    def test_holdout_records(self):
        journal = HERE / "holdout.jsonl"
        rows = measure.holdout(journal)
        self.assertEqual(len(rows), 288)
        self.assertEqual(Counter(r["arm"] for r in rows), dict(blasto=144, typescript=144))
        lines = journal.read_bytes().splitlines(keepends=True)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "test.jsonl"
            for invalid in [lines[1:], [*lines, lines[0]],
                            [json.dumps(dict(json.loads(lines[0]), prompt_sha256="wrong")).encode() + b"\n",
                             *lines[1:]]]:
                path.write_bytes(b"".join(invalid))
                with self.assertRaises(ValueError):
                    measure.holdout(path)

    def test_repair_probes_never_show_scored_cases(self):
        self.assertEqual(collect.verify(True), "69223629c0e49192e1cb83fc080be44846c622ccc3929235aadd06dc2ccd2977")
        for task in tasks():
            key = task["id"]
            if key in measure.DEMONSTRATIONS:
                public = measure.DEMONSTRATIONS[key][0]
                self.assertNotIn(public, [args for args, _ in task["cases"] + measure.EXTRA[key]])
        for model in collect.server.MODELS:
            original = {(t["id"], arm): body for t, arm, body in collect.trials(model)}
            for task, arm, body in collect.trials(model, True):
                base = original[task["id"], arm]
                self.assertEqual(body["max_tokens"], base["max_tokens"])
                self.assertEqual(body["messages"][0], base["messages"][0])
                self.assertTrue(body["messages"][1]["content"].startswith(base["messages"][1]["content"]))

    def test_probe_protocols_use_the_same_cases(self):
        self.assertEqual(collect.verify(control=True),
                         "823162d6fb11ac85132fe5669c1f776eee85ff4d1ae40372c8b702df2b0d6827")
        control = list(collect.trials("qwen05", control=True))
        example = list(collect.trials("qwen05", example=True))
        self.assertEqual(len(control), 12)
        for (left, a, _), (right, b, _) in zip(control, example, strict=True):
            self.assertEqual((left, a), (right, b))
            cases = left["cases"] + measure.EXTRA[left["id"]]
            self.assertEqual(len(cases), len({tuple(args) for args, _ in cases}))

    def test_probe_records_are_paired(self):
        control = measure.holdout(HERE / "control.jsonl", control=True)
        example = measure.holdout(HERE / "example.jsonl", example=True)
        self.assertEqual(len(control), 72)
        key = lambda r: (r["model"], r["arm"], r["id"])
        for left, right in zip(sorted(control, key=key), sorted(example, key=key), strict=True):
            self.assertEqual(key(left), key(right))
            self.assertEqual(left["cases"], right["cases"])
            self.assertNotEqual(left["prompt_sha256"], right["prompt_sha256"])
        with self.assertRaises(ValueError):
            measure.holdout(HERE / "control.jsonl", example=True)

    def test_reply_cannot_become_approval_by_filling_in_a_score(self):
        path = HERE / "holdout.jsonl"
        first, rest = path.read_bytes().split(b"\n", 1)
        with tempfile.TemporaryDirectory() as tmp:
            fake = Path(tmp) / "reply.jsonl"
            fake.write_bytes(json.dumps(dict(json.loads(first), checked=True)).encode() + b"\n" + rest)
            with self.assertRaises(ValueError):
                measure.holdout(fake)

    def test_reference_rows_are_not_in_the_training_pool(self):
        sys.path.insert(0, str(HERE.parent / "training-v2"))
        import export_pool
        import diversity
        refs = [fixture(t, "blasto") for t in tasks()]
        old = [json.loads(line) for line in (HERE / "pr117.jsonl").read_bytes().splitlines()]
        references = {r["code"].strip() for r in refs} | {t["solution"].strip() for t in old}
        reference_tokens = {tuple(diversity.TOKEN.findall(source)) for source in references}
        reference_shapes = {diversity.shape(r["code"]) for r in refs}
        prompts = {r["task"] for r in refs if r["task"]}
        for item in export_pool.records():
            row = item["row"]
            self.assertNotIn(tuple(diversity.TOKEN.findall(row["source"])), reference_tokens)
            self.assertNotIn(diversity.shape(row["source"]), reference_shapes)
            self.assertNotIn(row["task"].strip(), prompts)

    def test_one_line_limit_for_historical_repairs(self):
        sample = dict(finish_reason="stop", bug="one\ntwo\nthree\n", line=2)
        self.assertEqual(measure.proposal(dict(sample, reply="new\n")), "one\nnew\nthree\n")
        for reply in ["", "   ", "new\nmore", "new\rnew"]:
            self.assertIsNone(measure.proposal(dict(sample, reply=reply)))

    def test_inspection_never_executes_answers(self):
        with patch.object(measure.replay, "run", return_value=(None, None)) as run:
            row = dict(source="answer", model="q", id="x", cases=[], params=[])
            rows = [dict(row, arm=arm) for arm in ("typescript", "blasto")]
            with self.assertRaisesRegex(ValueError, "Inspect"):
                measure.score(["sandbox"], rows, "wrong-digest")
            run.assert_called_once_with(["sandbox"], dict(params=[], names=[], cases=[]), "answer", "suggest")
            self.assertNotIn("checked", rows[0])


if __name__ == "__main__":
    unittest.main()
