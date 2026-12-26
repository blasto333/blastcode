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


class BlastoCoverage(unittest.TestCase):
    """Strict coverage of routes, commands and screens in .blasto files."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        write(self.root / "CLAUDE.md", "See spec/app.blastospec.\n")
        write(self.root / "AGENTS.md", "See spec/app.blastospec.\n")
        self.spec("A seat counter.")
        write(self.root / "blastospec.enforcement.json", json.dumps(
            {"coverage_check": "required", "require_spec": "required", "cross_repo": "off",
             "scheduled_review": "off", "pr_reminder": "off", "spec_ask_check": "off"}))

    def tearDown(self):
        self.tmp.cleanup()

    def spec(self, purpose, **extra):
        write(self.root / "spec" / "app.blastospec", json.dumps({"purpose": purpose, **extra}))

    def check(self, source=None, name="src/main.blasto"):
        if source is not None:
            write(self.root / name, source)
        env = {k: v for k, v in os.environ.items() if not k.startswith("BLASTOSPEC_") and k != "GITHUB_ACTIONS"}
        result = subprocess.run(
            [sys.executable, str(SCRIPT), "--root", str(self.root), "--json"],
            check=False, capture_output=True, text=True, env=env,
        )
        return result.returncode, json.loads(result.stdout)["findings"]

    def assert_gaps(self, source, *expected, name="src/main.blasto"):
        code, findings = self.check(source, name)
        self.assertEqual(code, 1 if expected else 0, findings)
        self.assertEqual(sorted(g.split(" (")[0] for g in findings["coverage_check"]), sorted(expected))

    def test_get_routes_count_at_any_path(self):
        source = '@GET("/", "message")\nfunction hi(): string { return "Hi"; }\n' \
                 '@GET("/seats", "left", guests <= 5)\nfunction seats(guests: u8): u8 { return 5 - guests; }\n'
        self.assert_gaps(source, "GET /", "GET /seats")
        self.spec("Serve GET / and GET /seats.")
        self.assert_gaps(source)

    def test_endpoint_path_in_provides_lists_a_route(self):
        self.spec("Seats.", provides=[{"endpoints": [{"method": "GET", "path": "/seats"}]}])
        self.assert_gaps('@GET("/seats")\nfunction seats(): u8 { return 5; }\n')

    def test_comparisons(self):
        self.assert_gaps(
            'if (path == "/api/a") { }\nif (url.pathname === "/api/b") { }\n'
            'if (path !== "/api/c") { }\nif req.url() == "/api/d" { }\nif (request === "GET /api/e") { }\n',
            "/api/a", "/api/b", "/api/c", "/api/d", "GET /api/e")

    def test_match_arms(self):
        self.assert_gaps(
            'match (path) { "/api/a" | "/api/b" => { }, _ => { } }\n'
            'match (m, p) { ("POST", "/api/c") => 1, ("GET", "/api/d") if ready => 2, _ => 3 }\n',
            "/api/a", "/api/b", "POST /api/c", "GET /api/d")

    def test_prefix_needs_a_path_under_it(self):
        source = 'if (path.startsWith("/api/notes/")) { }\n'
        self.assert_gaps(source, "/api/notes/*")
        self.spec("GET /api/notes")
        self.assert_gaps(source, "/api/notes/*")
        self.spec("DELETE /api/notes/{id}")
        self.assert_gaps(source)

    def test_comments_tests_and_client_calls_are_not_routes(self):
        self.assert_gaps(
            '// @GET("/old")\n/// path === "/api/old"\n'
            'test(handle("GET /api/unknown") === "error");\n'
            'const page = get("https://example.com/v1/menu"); // path === "/api/older"\n'
            'const data = request("GET", "/api/other");\n')

    def test_web_address_does_not_hide_a_route(self):
        self.assert_gaps('const site = "https://example.com"; if (path === "/api/a") { }\n', "/api/a")

    def test_commands_and_screens(self):
        self.assert_gaps("const help = `\n  blasto count [file]\n`;\n", "CLI command 'blasto count' is not listed in the BlastoSpec.")
        self.assert_gaps("const help = 1;\n")
        self.assert_gaps("const x = 1;\n", "Screen src/seats_page.blasto is not listed in the BlastoSpec.", name="src/seats_page.blasto")
        self.spec("seats_page.blasto shows the seats left.")
        self.assert_gaps("const page = `<!doctype html><h1>Seats</h1>`;\n",
                         "Screen src/main.blasto is not listed in the BlastoSpec.")

    def test_examples_are_skipped(self):
        self.assert_gaps('@GET("/seats")\nfunction seats(): u8 { return 5; }\n', name="examples/seats.blasto")

    def test_required_spec_fails_when_missing(self):
        (self.root / "spec" / "app.blastospec").unlink()
        code, findings = self.check()
        self.assertEqual(code, 1)
        self.assertIn("No BlastoSpec file found", findings["require_spec"][0])


class SettingsFile(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        write(self.root / "CLAUDE.md", "See spec/app.blastospec.\n")
        write(self.root / "AGENTS.md", "See spec/app.blastospec.\n")
        write(self.root / "spec" / "app.blastospec", '{"purpose":"A seat counter."}')
        write(
            self.root / "blastospec.enforcement.json",
            json.dumps(
                {
                    "coverage_check": "required",
                    "require_spec": "required",
                    "cross_repo": "off",
                    "scheduled_review": "off",
                    "pr_reminder": "off",
                    "spec_ask_check": "off",
                }
            ),
        )

    def tearDown(self):
        self.tmp.cleanup()

    def run_check(self, env=None):
        merged = {k: v for k, v in os.environ.items() if not k.startswith("BLASTOSPEC_")}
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

    def test_broken_settings_fail_closed(self):
        for text in ("{not json", "[]", "null", '{"coverage_check":"Required"}'):
            write(self.root / "blastospec.enforcement.json", text)
            result, report = self.run_check()
            self.assertEqual(result.returncode, 1, text)
            self.assertTrue(report["fail"], text)
            self.assertTrue(report["notes"], text)

    def test_invalid_environment_override_fails_closed(self):
        result, report = self.run_check({"BLASTOSPEC_COVERAGE_CHECK": "nope"})
        self.assertEqual(result.returncode, 1)
        self.assertTrue(report["fail"])
        self.assertEqual(report["level"]["coverage_check"], "required")


class ThisRepository(unittest.TestCase):
    def test_coverage_and_spec_are_required(self):
        settings = json.loads((ROOT / "blastospec.enforcement.json").read_text(encoding="utf-8"))
        self.assertEqual(settings["coverage_check"], "required")
        self.assertEqual(settings["require_spec"], "required")


if __name__ == "__main__":
    unittest.main()
