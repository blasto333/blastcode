#!/usr/bin/env python3
"""Tests for the switchable BlastoSpec coverage checks, including spec_ask_check."""
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts" / "blastospec_coverage.py"


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


class SpecAskCheck(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        write(self.root / "CLAUDE.md", "See spec/app.blastospec.\n")
        write(self.root / "AGENTS.md", "See spec/app.blastospec.\n")
        write(
            self.root / ".github" / "pull_request_template.md",
            "Update the BlastoSpec when behavior changes.\n",
        )
        write(
            self.root / "src" / "main.rs",
            "const HELP: &str = \"\n  blasto spec ask [folder] question\n\";\n",
        )

    def tearDown(self):
        self.tmp.cleanup()

    def run_check(self, spec_text, settings=None, env=None):
        write(self.root / "spec" / "app.blastospec", spec_text)
        if settings is not None:
            write(self.root / "blastospec.enforcement.json", json.dumps(settings))
        merged = os.environ.copy()
        merged.pop("BLASTOSPEC_SPEC_ASK_CHECK", None)
        merged["GITHUB_ACTIONS"] = "true"
        if env:
            merged.update(env)
        result = subprocess.run(
            [sys.executable, str(SCRIPT), "--root", str(self.root), "--json"],
            check=False,
            capture_output=True,
            text=True,
            env=merged,
        )
        return result, json.loads(result.stdout)

    def test_missing_command_is_a_finding(self):
        result, report = self.run_check(
            '{"purpose":"A shop cart."}',
            {"spec_ask_check": "warn", "coverage_check": "off", "require_spec": "off",
             "cross_repo": "off", "scheduled_review": "off", "pr_reminder": "off"},
        )
        self.assertEqual(result.returncode, 0)
        self.assertTrue(any("blasto spec ask" in item for item in report["findings"]["spec_ask_check"]))

    def test_described_command_passes(self):
        result, report = self.run_check(
            '{"purpose":"blasto spec ask answers a question from the specs and works offline."}',
            {"spec_ask_check": "required", "coverage_check": "off", "require_spec": "off",
             "cross_repo": "off", "scheduled_review": "off", "pr_reminder": "off"},
        )
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertEqual(report["findings"]["spec_ask_check"], [])

    def test_required_fails_when_the_spec_omits_ask(self):
        result, report = self.run_check(
            '{"purpose":"A shop cart."}',
            {"spec_ask_check": "required", "coverage_check": "off", "require_spec": "off",
             "cross_repo": "off", "scheduled_review": "off", "pr_reminder": "off"},
        )
        self.assertEqual(result.returncode, 1)
        self.assertTrue(report["fail"])

    def test_off_skips_the_check(self):
        result, report = self.run_check(
            '{"purpose":"A shop cart."}',
            {"spec_ask_check": "off", "coverage_check": "off", "require_spec": "off",
             "cross_repo": "off", "scheduled_review": "off", "pr_reminder": "off"},
        )
        self.assertEqual(result.returncode, 0)
        self.assertEqual(report["findings"]["spec_ask_check"], [])
        self.assertIn("spec_ask_check: off", subprocess.run(
            [sys.executable, str(SCRIPT), "--root", str(self.root)],
            check=False, capture_output=True, text=True,
            env={**os.environ, "BLASTOSPEC_SPEC_ASK_CHECK": "off", "GITHUB_ACTIONS": "true"},
        ).stdout)

    def test_environment_variable_overrides_the_file(self):
        result, report = self.run_check(
            '{"purpose":"A shop cart."}',
            {"spec_ask_check": "warn", "coverage_check": "off", "require_spec": "off",
             "cross_repo": "off", "scheduled_review": "off", "pr_reminder": "off"},
            env={"BLASTOSPEC_SPEC_ASK_CHECK": "required"},
        )
        self.assertEqual(result.returncode, 1)
        self.assertEqual(report["level"]["spec_ask_check"], "required")

    def test_partial_description_asks_for_question_and_offline(self):
        _, report = self.run_check(
            '{"purpose":"Use blasto spec ask."}',
            {"spec_ask_check": "warn", "coverage_check": "off", "require_spec": "off",
             "cross_repo": "off", "scheduled_review": "off", "pr_reminder": "off"},
        )
        findings = " ".join(report["findings"]["spec_ask_check"])
        self.assertIn("question", findings)
        self.assertIn("offline", findings)


if __name__ == "__main__":
    unittest.main()
