"""Manual selection limits and review gates. No network, program execution or credentials."""
from contextlib import nullcontext
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import bench

BASE = dict(CHOICE="qwen15", SUITE="compact", SKILL="both", GUIDE="public", LIMIT="2",
            REPEATS="1", BUDGET="standard", CONFIRM_COST="false")


class Bench(unittest.TestCase):
    def test_presets_and_cost_gates(self):
        self.assertEqual(bench.plan(BASE)["requests"], 4)
        self.assertEqual(set(bench.plan(dict(BASE, CHOICE="local-six"))["models"]), set(bench.infer.MODELS))
        for options in (dict(CHOICE="unknown"), dict(CHOICE="frontier"), dict(CHOICE="openai"),
                        dict(OVERRIDE="abc"), dict(CHOICE="frontier", CONFIRM_COST="true", OVERRIDE="x"),
                        dict(CHOICE="gemini", CONFIRM_COST="true", OVERRIDE="../bad"),
                        dict(CHOICE="frontier", CONFIRM_COST="true", GUIDE="paired", REPEATS="3"),
                        dict(LIMIT="all", GUIDE="all", SUITE="mixed", REPEATS="2")):
            with self.subTest(options=options), self.assertRaises(ValueError):
                bench.plan(dict(BASE, **options))
        spec = bench.plan(dict(BASE, CHOICE="frontier", LIMIT="all", CONFIRM_COST="true"))
        self.assertEqual(len(spec["models"]) * spec["requests"], 48)
        settings = {}
        for name in spec["models"]:
            with self.assertRaises(ValueError):
                bench.preflight(spec, settings)
            settings["HAS_" + name.upper()] = "true"
            settings[name.upper() + "_MODEL"] = "sample-2.5"
        bench.preflight(spec, settings)

    def test_score_new_inputs_without_changing_the_model_request(self):
        spec = bench.plan(dict(BASE, SUITE="lines", LIMIT="2", GUIDE="paired"))["config"]
        pairs = [(dict(skill=skill, arm=arm), task) for _, arm, skill, task in bench.selection(spec)]
        self.assertIs(bench.scoring_inputs(pairs, "lines", "0"), pairs)
        fresh = bench.scoring_inputs(pairs, "lines", "42")
        for (row, original), (identity, task) in zip(pairs, fresh, strict=True):
            self.assertEqual(row, identity)
            def prompt(data):
                return bench.messages("qwen15", spec, row["arm"], row["skill"], data)
            self.assertEqual(prompt(original), prompt(task))
            if row["skill"] == "write":
                self.assertNotEqual(original["cases"], task["cases"])
            else:
                self.assertEqual(original, task)
        for suite, seed in [("compact", "1"), ("lines", "-1"), ("lines", "1000000"), ("lines", "00")]:
            with self.assertRaises(ValueError):
                bench.scoring_inputs(pairs, suite, seed)

    def test_all_suites(self):
        bench.verify_inputs()
        for suite in bench.SUITES:
            plan = bench.plan(dict(BASE, SUITE=suite, LIMIT="all", GUIDE="all"))
            self.assertEqual(plan["requests"], {"compact": 48, "lines": 108}.get(suite, 192))
            for _, arm, skill, task in bench.selection(plan["config"]):
                body = bench.messages("qwen15", plan["config"], arm, skill, task)
                self.assertEqual(len(body["messages"]), 2)
                user = body["messages"][-1]["content"]
                self.assertIn("function main(", task["source"])
                if skill == "read":
                    self.assertIn(task["source"].strip(), user)
                if arm == "header":
                    self.assertIn("function main(", user)
                    self.assertTrue(user.endswith("): void {"))
                if skill == "write":
                    self.assertEqual(len(task["cases"]), 5)
                    self.assertNotIn(task["source"], body["messages"][-1]["content"])

    def test_lines_counts_and_provider_limits(self):
        full = dict(BASE, SUITE="lines", LIMIT="all")
        self.assertEqual(bench.plan(dict(full, SKILL="read"))["requests"], 24)
        self.assertEqual(bench.plan(dict(full, SKILL="write"))["requests"], 12)
        self.assertEqual(bench.plan(dict(full, LIMIT="16"))["requests"], 28)
        self.assertEqual(bench.plan(dict(full, CHOICE="local-six", GUIDE="paired"))["requests"], 72)
        paid = dict(full, CHOICE="openai", CONFIRM_COST="true")
        self.assertEqual(bench.plan(paid)["requests"], 36)
        for changes in (dict(CONFIRM_COST="false"), dict(GUIDE="paired"), dict(CHOICE="frontier")):
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                bench.plan(dict(paid, **changes))

    def test_lines_requests_are_independent_of_solutions(self):
        config = bench.plan(dict(BASE, SUITE="lines", LIMIT="all", GUIDE="all"))["config"]
        for _, arm, skill, task in bench.selection(config):
            hidden = ({"expected": "private"} if skill == "read" else
                      {"source": "private", "cases": [[["private"], "private"]]})
            self.assertEqual(bench.messages("qwen05", config, arm, skill, task),
                             bench.messages("qwen05", config, arm, skill, dict(task, **hidden)))

    def test_lines_hosted_round_trip(self):
        spec = bench.plan(dict(BASE, SUITE="lines", CHOICE="anthropic", LIMIT="all", CONFIRM_COST="true"))
        sample = dict(finish="stop", prompt_tokens=64, completion_tokens=8)
        with patch.object(bench.hosted, "ask", side_effect=[
            dict(sample, text=task.get("expected", "unreviewed"))
            for _, _, _, task in bench.selection(spec["config"])
        ]):
            data = bench.collect(spec["config"], "anthropic", "test-model", "dummy-credential")
        pairs = bench.validated(data)
        self.assertEqual(sum(row.get("correct", False) for row, _ in pairs), 24)
        self.assertEqual(sum(row["skill"] == "write" for row, _ in pairs), 12)
        data["rows"][0]["text"] = data["rows"][0]["text"].splitlines()[0]
        self.assertFalse(bench.validated(data)[0][0]["correct"])

    def test_hosted_artifact_binds_endpoint_without_credential(self):
        spec = bench.plan(dict(BASE, CHOICE="gemini", CONFIRM_COST="true"))
        sample = dict(text="one", finish="stop", prompt_tokens=128, completion_tokens=1)
        with patch.object(bench.hosted, "ask", return_value=sample) as ask:
            data = bench.collect(spec["config"], "gemini", "test-model", "dummy-credential")
        self.assertEqual(ask.call_count, 4)
        self.assertNotIn(b"dummy-credential", bench.encode(data))
        self.assertEqual(len(bench.validated(data)), 4)
        for key, value in (("model_id", "new"), ("rows", data["rows"][:-1]),
                           ("label", "openai"), ("rows", list(reversed(data["rows"])))):
            with self.assertRaises(ValueError):
                bench.validated(dict(data, **{key: value}))

    def test_review_and_second_digest(self):
        spec = bench.plan(dict(BASE, LIMIT="1", SKILL="write"))
        sample = dict(text="bad", finish="stop", prompt_tokens=144, completion_tokens=1)
        with patch.object(bench.server, "running", return_value=nullcontext()), \
                patch.object(bench.infer, "ask", return_value=sample):
            data = bench.collect(spec["config"], "qwen15", "qwen15", None)
        pairs = bench.validated(data)
        first = (bench.replay.rejected("parse"), [dict(start=0, end=3, replace="good")])
        with patch.object(bench.replay, "run", return_value=first) as run:
            runs, edits = bench.scoring(pairs, [], "")
            self.assertEqual(run.call_count, 1)
            self.assertIsNone(runs[0]["after"])
            self.assertEqual(edits[0]["code"], "good")
            with self.assertRaises(ValueError):
                bench.scoring(pairs, [], "0" * 64)
            self.assertEqual(run.call_count, 2)
            digest = bench.infer.digest(bench.encode(edits))
            bench.scoring(pairs, [], digest)
            self.assertEqual(run.call_count, 4)
            self.assertEqual(run.call_args.args[-2:], ("good", "verify"))


if __name__ == "__main__":
    unittest.main()
