"""Exercise both WinGet submission checks with a read-only fake GitHub API."""

from contextlib import redirect_stdout
import importlib.util
from io import StringIO
import os
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("winget", Path(__file__).with_name("submit-winget.py"))
winget = importlib.util.module_from_spec(spec)
spec.loader.exec_module(winget)
VERSION = "0.4.0"
PACKAGE_DIR = f"{winget.UPSTREAM}/contents/{winget.PREFIX}"


class ReadOnlyTests(unittest.TestCase):
    def test_check_token_cannot_submit(self):
        with patch.dict(os.environ, {"WINGET_READ_TOKEN": "read-fixture"}, clear=True), \
                patch.object(winget, "urlopen") as send:
            send.return_value.__enter__.return_value = StringIO("{}")
            self.assertEqual(winget.api("/repos/blasto333/blasto"), {})
            request = send.call_args.args[0]
            self.assertEqual(request.get_method(), "GET")
            self.assertEqual(request.get_header("Authorization"), "Bearer read-fixture")
            with self.assertRaisesRegex(SystemExit, "WINGET_TOKEN"):
                winget.api(winget.FORK + "/git/refs", {"ref": "fixture"})
            send.assert_called_once()


class SubmissionTests(unittest.TestCase):
    def setUp(self):
        temp = Path(self.enterContext(TemporaryDirectory()))
        self.log = self.enterContext(redirect_stdout(StringIO()))
        self.output = temp / "output"
        self.summary = temp / "summary"
        self.enterContext(patch.dict(os.environ, {
            "GITHUB_OUTPUT": str(self.output), "GITHUB_STEP_SUMMARY": str(self.summary),
            "WINGET_TOKEN": "fixture", "PUBLISH": "true",
        }, clear=True))
        self.files = [{"filename": f"{winget.PREFIX}/0.3.0/{winget.PACKAGE}.yaml"}]
        self.search = {"items": [{"number": 123}], "total_count": 1, "incomplete_results": False}
        self.responses = {
            "/user": {"login": "blasto333"},
            winget.FORK: {"parent": {"full_name": "microsoft/winget-pkgs"}},
            f"/repos/blasto333/blasto/releases/tags/v{VERSION}": {
                "draft": False, "assets": [{"name": "SHA256SUMS"}, {"name": f"Blasto-{VERSION}-x64.msi"}],
            },
            f"{PACKAGE_DIR}/{VERSION}": None,
            PACKAGE_DIR: None,
            f"{winget.UPSTREAM}/pulls/123/files?per_page=100": self.files,
        }
        self.enterContext(patch.object(winget, "api", side_effect=self.read))

    def read(self, path, body=None, *, optional=False):
        self.assertIsNone(body, "Duplicate checks must never write to GitHub")
        if path.startswith("/search/issues?"):
            return self.search
        return self.responses[path]

    def test_wait_for_initial_submission_then_retry(self):
        winget.check(VERSION)
        self.assertFalse(self.output.exists())
        message = self.summary.read_text()
        self.assertIn("::warning::", self.log.getvalue())
        self.assertIn("deferred", message)
        self.assertIn("/pull/123", message)
        self.assertIn(f"rerun only the winget channel for {VERSION}", message)
        self.responses[PACKAGE_DIR] = [{"name": "0.3.0"}]
        winget.check(VERSION)
        self.assertEqual(self.output.read_text(), "ready=true\n")

    def test_recheck_before_writing_to_fork(self):
        self.search.update(items=[], total_count=0)
        winget.check(VERSION)
        self.assertEqual(self.output.read_text(), "ready=true\n")
        self.search.update(items=[{"number": 123}], total_count=1)
        winget.submit(VERSION)
        self.assertIn("deferred", self.summary.read_text())

    def test_same_version_still_skips_after_first_merge(self):
        self.responses[PACKAGE_DIR] = [{"name": "0.3.0"}]
        self.files[0]["filename"] = f"{winget.PREFIX}/{VERSION}/{winget.PACKAGE}.yaml"
        winget.check(VERSION)
        self.assertFalse(self.output.exists())
        self.assertIn("already open", self.summary.read_text())

    def test_ignore_similar_package_names(self):
        self.files[0]["filename"] = f"{winget.PREFIX}Tools/0.3.0/other.yaml"
        winget.check(VERSION)
        self.assertEqual(self.output.read_text(), "ready=true\n")

    def test_incomplete_search_stops_submission(self):
        self.search["incomplete_results"] = True
        with self.assertRaisesRegex(SystemExit, "Incomplete WinGet duplicate check"):
            winget.check(VERSION)
        self.assertFalse(self.output.exists())


if __name__ == "__main__":
    unittest.main()
