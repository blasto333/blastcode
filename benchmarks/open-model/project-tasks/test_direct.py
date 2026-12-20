"""Exercise the known-file baseline with inert replies and no Blasto process."""
from contextlib import nullcontext, redirect_stdout
import io
import json
import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import Mock, patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import trial

ENV = dict(CHOICE="qwen15", LABEL="qwen15", SIZE="small", MODE="direct",
           SKILL="read", READING="output", REPEATS="1")
OUTPUT = "Night Bus (90 min)\nNo break"


def reply(text, finish="stop"):
    return dict(text=text, finish=finish, prompt_tokens=38, completion_tokens=7, elapsed_ms=12)


def score(row):
    return trial.scored_rows(dict(model="qwen15", rows=[row]), ["mock-sandbox"])[0]


class Direct(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.object(trial.context, "_map", side_effect=AssertionError("no CLI")))
        self.replay = self.enterContext(patch.object(trial.replay, "run"))

    def test_budget_and_unchanged_comparison(self):
        env = dict(ENV, CHOICE="openai", CONFIRM_COST="true", SIZE="all", SKILL="all", REPEATS="3")
        _, config = trial.configuration(env)
        jobs = list(trial.cells(config))
        self.assertEqual(len(jobs), 27)
        for cell in jobs:
            self.assertEqual(cell["mode"], "none" if cell["skill"] == "build" else "direct")
        output = io.StringIO()
        with redirect_stdout(output):
            trial.plan(env)
        self.assertIn("27 requests per model", output.getvalue())
        self.assertIn("19584 output tokens per model", output.getvalue())
        with self.assertRaises(ValueError):
            trial.configuration(dict(env, CONFIRM_COST="false"))
        with self.assertRaises(ValueError):
            trial.configuration(dict(env, MODE="all"))
        _, original = trial.configuration(dict(env, MODE="all", REPEATS="1"))
        modes = [c["mode"] for c in trial.cells(original)]
        self.assertEqual(modes, ["files", "saved", "cli", "none", "files", "saved", "cli"] * 3)

    def test_one_request_matches_successful_second_turn(self):
        source = (HERE / "fixtures/medium/timing.blasto").read_text(encoding="utf8")
        for skill, reading in (("read", "helper"), ("read", "output"), ("repair", "helper")):
            with self.subTest(skill=skill, reading=reading):
                cell, = trial.cells(dict(size="medium", skill=skill, mode="direct",
                                         repeats=1, reading=reading))
                lookup = Mock(side_effect=[reply("timing.blasto"), reply("guess")])
                trial.attempt(dict(cell, mode="files"), None, lookup)
                self.assertEqual(lookup.call_count, 2)
                direct = Mock(return_value=reply("guess"))
                with patch.object(trial.context, "index", side_effect=AssertionError("no listing")):
                    row = trial.attempt(cell, None, direct)
                direct.assert_called_once()
                self.assertEqual(direct.call_args, lookup.call_args)
                self.assertEqual(len(row["turns"]), 1)
                _, messages, limit = direct.call_args.args
                self.assertEqual(limit, trial.BUDGET[skill])
                self.assertIn(source, messages[-1]["content"])
                prompt = "\n".join(m["content"] for m in messages)
                for hidden in ("Available files", "archive.blasto", "function file_stem",
                               "Episode 132 s", "Episode 129 s", "(parts - 1) * pause"):
                    self.assertNotIn(hidden, prompt)

    def test_collect_review_and_score_exact_wrong_and_truncated_output(self):
        replies = [reply(OUTPUT), reply(OUTPUT + " "), reply(OUTPUT, "length")]
        for item in replies:
            item.pop("elapsed_ms")
        self.enterContext(patch.dict(os.environ, {}, clear=True))
        self.enterContext(patch.object(trial.server, "running", return_value=nullcontext()))
        ask = self.enterContext(patch.object(trial.infer, "ask", side_effect=replies))
        self.enterContext(patch.object(trial, "maps", side_effect=AssertionError("no maps")))
        with TemporaryDirectory() as folder, redirect_stdout(io.StringIO()):
            path = Path(folder) / "answers.json"
            trial.collect(dict(ENV, REPEATS="3"), None, path)
            raw = path.read_bytes()
        data = trial.checked(raw, trial.digest(raw), None)
        self.assertEqual(ask.call_count, 3)
        rows = trial.scored_rows(data, None)
        self.assertEqual([r["correct"] for r in rows], [True, False, False])
        self.assertEqual([r["finish"] for r in rows], ["stop", "stop", "length"])
        for row in rows:
            self.assertEqual(row["mode"], "direct")
            self.assertIsNone(row["located"])
            self.assertEqual((row["selection"], row["entry"]), ("", ""))
            self.assertEqual((row["prompt_tokens"], row["completion_tokens"]), (38, 7))
        self.replay.assert_not_called()
        turns = data["rows"][0]["turns"]
        turns.append(turns[0])
        changed = json.dumps(data).encode()
        with self.assertRaises(ValueError):
            trial.checked(changed, trial.digest(changed), None)

    def test_helper_name_still_required_and_failed_lookup_still_misses(self):
        cell = dict(mode="direct", size="small", skill="read", repeat=1)
        exact = "intermission\n" + OUTPUT
        for text in (exact, OUTPUT):
            row = trial.attempt(cell, None, Mock(return_value=reply(text)))
            self.assertEqual(score(row)["correct"], text == exact)
        for mode in ("files", "saved"):
            row = trial.attempt(dict(cell, mode=mode), None, Mock(return_value=reply(exact)))
            result = score(row)
            self.assertEqual(result["finish"], "selection")
            self.assertIs(result["located"], False)
            self.assertFalse(result["correct"])
        self.replay.assert_not_called()

    def test_repair_must_finish_before_verification(self):
        cell = dict(mode="direct", size="small", skill="repair", repeat=1)
        fix = ('function intermission(minutes: u32): string {\n'
               '    return minutes >= 90 ? "With a break" : "No break";\n}')
        truncated = trial.attempt(cell, None, Mock(return_value=reply(fix, "length")))
        self.assertFalse(score(truncated)["correct"])
        self.replay.assert_not_called()
        count = len(trial.scoring._task("small", "repair")["cases"])
        self.replay.return_value = (dict(compiled=True, names=True, params=True, tests=True,
                                         disagreement=False, passed=count, native_ms=1, wasi_ms=2), None)
        result = score(trial.attempt(cell, None, Mock(return_value=reply(fix))))
        self.replay.assert_called_once()
        self.assertTrue(result["correct"])
        self.assertIsNone(result["located"])
        self.assertEqual(result["elapsed_ms"], 12)


if __name__ == "__main__":
    unittest.main()
