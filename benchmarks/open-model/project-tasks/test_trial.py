"""End-to-end project collection and review checks, using inert replies only."""
from contextlib import nullcontext, redirect_stdout
import io
import json
import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import trial
import archive_report

ENV = dict(CHOICE="qwen15", LABEL="qwen15", SIZE="small", MODE="saved", SKILL="read", REPEATS="1")


def reply(text, finish="stop"):
    return dict(text=text, finish=finish, prompt_tokens=50, completion_tokens=8)


class Experiment(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(TemporaryDirectory()))
        self.out = self.root / "project.json"
        self.enterContext(redirect_stdout(io.StringIO()))
        self.enterContext(patch.dict(os.environ, {}, clear=True))
        self.enterContext(patch.object(trial.server, "running", return_value=nullcontext()))
        self.ask = self.enterContext(patch.object(trial.infer, "ask"))
        self.hosted = self.enterContext(patch.object(trial.hosted, "ask"))
        self.enterContext(patch.object(trial.replay, "run", side_effect=AssertionError("no execution")))

    def test_reviewed_pilot_requests(self):
        folder = HERE / "evidence"
        for entry in (folder / "SHA256SUMS").read_text().splitlines():
            digest, name = entry.split()
            raw = (folder / name).read_bytes()
            with archive_report.historical_inputs():
                trial.checked(raw, digest, None)
            with self.assertRaises(ValueError):
                trial.checked(raw, digest, None)

    def test_six_model_archive(self):
        self.assertEqual(archive_report.rebuild(),
                         (archive_report.FOLDER / "README.md").read_text(encoding="utf8"))

    def test_current_guides_only_and_no_reference_solution(self):
        self.assertEqual(trial.GUIDE, (HERE.parent / "evaluation/cards.txt").read_text())
        self.assertIn("function main", trial.GUIDE)
        for size in trial.SIZES:
            for skill in ("build", "repair"):
                cell = dict(size=size, skill=skill, mode="none" if skill == "build" else "direct", repeat=1)
                self.ask.return_value = dict(reply("guess"), elapsed_ms=1)
                trial.attempt(cell, None, self.ask)
                _, messages, _ = self.ask.call_args.args
                prompt = "\n".join(m["content"] for m in messages)
                task = trial.scoring._task(size, skill)
                if skill == "repair":
                    self.assertIn("starting with function", prompt)
                    self.assertIn("return expression", prompt)
                    self.assertIn(task["before"], prompt)
                    self.assertNotIn(task["after"], prompt)
                else:
                    self.assertNotIn(task["source"], prompt)
                    self.assertIn("console.log", prompt)
                    for name, param in zip(task["names"], task["params"], strict=True):
                        self.assertIn(name + " (" + param, task["task"])
                self.assertNotIn("!pure", prompt)
                self.assertNotIn("fn main", prompt)

    def test_grid_and_cost(self):
        models, config = trial.configuration(dict(ENV, CHOICE="local-six", SIZE="all", MODE="all", SKILL="all"))
        self.assertEqual(set(models), set(trial.infer.MODELS))
        jobs = list(trial.cells(config))
        self.assertEqual(len(jobs), 21)
        self.assertEqual(sum(c["mode"] == "none" for c in jobs), 3)
        self.assertEqual(len(list(trial.cells(dict(config, repeats=3)))), 63)
        for field, value in [("CHOICE", "openai"), ("SIZE", "huge"), ("MODE", "shell"),
                             ("SKILL", "eval"), ("REPEATS", "4"), ("CHOICE", "any")]:
            with self.assertRaises(ValueError):
                trial.configuration(dict(ENV, **{field: value}))
        trial.plan(dict(ENV, CHOICE="gemini", CONFIRM_COST="true", GITHUB_OUTPUT=str(self.out)))
        self.assertEqual(self.out.read_text(), 'models=["gemini"]\npaid=true\n')
        self.hosted.assert_not_called()

    def test_read_round_trip_without_cli_or_evaluator_input(self):
        answer = "intermission\nNight Bus (90 min)\nNo break"
        self.ask.side_effect = [reply("main.blasto"), reply(answer)]
        with patch.object(trial.context, "_map", side_effect=AssertionError("no CLI")):
            trial.collect(ENV, None, self.out)
            raw = self.out.read_bytes()
            data = trial.checked(raw, trial.digest(raw), None)
            result = trial.score(data, None)
        self.assertIn("1/1 | 1/1", result)
        self.assertIn("100 | 16", result)
        self.assertEqual(self.ask.call_count, 2)
        for _, body in [c.args for c in self.ask.call_args_list]:
            request = json.loads(body)
            self.assertNotIn(answer, str(request))
            self.assertNotIn("Spring", str(request))
            self.assertNotIn("minutes >= 90", str(request))
        with self.assertRaises(ValueError):
            trial.checked(raw, "0" * 64, None)
        with patch.dict(os.environ, LABEL="smol17"), self.assertRaises(ValueError):
            trial.checked(raw, trial.digest(raw), None)
        data["rows"][0]["turns"][1]["request"] = "0" * 64
        changed = json.dumps(data).encode()
        with self.assertRaises(ValueError):
            trial.checked(changed, trial.digest(changed), None)

    def test_wrong_file_and_interrupted_selections_count(self):
        self.ask.side_effect = [reply("../small.json"), reply("main.blasto", "length"), reply("no")]
        trial.collect(dict(ENV, MODE="files", SKILL="repair", REPEATS="3"), None, self.out)
        raw = self.out.read_bytes()
        data = trial.checked(raw, trial.digest(raw), None)
        self.assertIn("0/3 | 0/3 | — | 3/3", trial.score(data, None))
        self.assertEqual(self.ask.call_count, 3)

    def test_output_only_uses_public_arguments_and_scores_without_helper_name(self):
        self.ask.side_effect = [reply("main.blasto"), reply("Night Bus (90 min)\nNo break")]
        trial.collect(dict(ENV, READING="output"), None, self.out)
        raw = self.out.read_bytes()
        data = trial.checked(raw, trial.digest(raw), None)
        question = json.loads(self.ask.call_args.args[1])["messages"][1]["content"]
        self.assertIn('["Night Bus", "90"]', question)
        self.assertNotIn("Night Bus (90 min)", question)
        report = trial.score(data, None)
        self.assertIn("output only", report)
        self.assertIn("1/1 | 1/1", report)

    def test_unrelated_file_never_reveals_the_correct_one(self):
        self.ask.side_effect = [reply("archive.blasto"), reply("guess")]
        trial.collect(dict(ENV, SIZE="medium"), None, self.out)
        last = json.loads(self.ask.call_args.args[1])["messages"][1]["content"]
        self.assertIn("File archive.blasto", last)
        self.assertNotIn("function silence", last)
        self.assertNotIn("132 s", last)

    def test_hosted_cap_and_incomplete_answers(self):
        env = dict(ENV, CHOICE="openai", LABEL="openai", MODEL_ID="gpt-test",
                   PROVIDER_KEY="private", CONFIRM_COST="true", SKILL="build", SIZE="all")
        with self.assertRaises(ValueError):
            trial.configuration(dict(env, REPEATS="2", MODE="all", SKILL="all"))
        self.hosted.side_effect = [reply("first"), RuntimeError("unavailable")]
        with self.assertRaises(RuntimeError):
            trial.collect(env, None, self.out)
        self.assertFalse(self.out.exists())
        raw = self.out.with_suffix(".partial.json").read_bytes()
        self.assertNotIn(b"private", raw)
        self.assertNotIn(b"unavailable", raw)
        self.assertEqual(len(json.loads(raw)["rows"]), 1)
        with self.assertRaises(ValueError):
            trial.checked(raw, trial.digest(raw), None)
        self.assertEqual(self.hosted.call_count, 2)

    def test_single_build_uses_only_task_and_guide(self):
        self.hosted.return_value = reply("some code")
        env = dict(ENV, CHOICE="anthropic", LABEL="anthropic", MODE="all", MODEL_ID="claude-test",
                   PROVIDER_KEY="private", CONFIRM_COST="true", SKILL="build")
        trial.collect(env, None, self.out)
        self.ask.assert_not_called()
        self.hosted.assert_called_once()
        self.assertNotIn(b"private", self.out.read_bytes())
        task = json.loads((HERE / "build/small.json").read_bytes())
        self.assertEqual(self.hosted.call_args.args[3][1]["content"], task["task"])
        with self.assertRaises(ValueError):
            trial.collect(env, None, self.out)
        self.hosted.assert_called_once()


if __name__ == "__main__":
    unittest.main()
