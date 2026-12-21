"""Offline safety and scheduling checks. No real CLI session is launched."""
import contextlib
import fcntl
import io
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import threading
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import run as queue


class Controls(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.state = Path(folder.name).resolve()
        self.base = self.state / "source"
        self.base.mkdir()
        (self.state / "queue.json").write_text("{}")
        self.opts = SimpleNamespace(state=self.state, jobs=3, blasto=1, spec=1, ai=1,
                                    timeout=5, limit=6)
        self.tasks = queue.catalog(50)
        self.states = {k: "ACTIVE" for k in (*queue.SCOPES, "COORDINATOR")}
        self.log = io.StringIO()
        with contextlib.redirect_stdout(self.log):
            queue.configure(self.opts, True)

    def test_100_and_50(self):
        full = queue.catalog(100)
        self.assertEqual(list(self.tasks.items()), list(full.items())[:50])
        for role, count in zip(queue.SCOPES, (40, 30, 30)):
            self.assertEqual(sum(k.startswith(role) for k in full), count)
            self.assertEqual(sum(k.startswith(role) for k in self.tasks), count // 2)

    def test_cap_each_role_and_pause_all(self):
        limits = queue.read_caps(self.state)
        pending = ["BLASTO-001", "AI-003"]
        self.assertEqual(queue.choose(self.tasks, pending, queue.SCOPES, limits), "SPEC-002")
        self.assertIsNone(queue.choose(self.tasks, pending, ["AI"], limits))
        self.assertIsNone(queue.choose(self.tasks, [], queue.SCOPES, dict(limits, jobs=0)))
        for n in (-1, 7, True, None):
            with self.assertRaises(ValueError):
                queue.validate_caps(dict(limits, blasto=n))

    def test_live_controls_and_resume(self):
        completed = []
        self.opts.jobs = 1
        self.opts.limit = 4
        queue.configure(self.opts)

        def fake(job, text, timeout):
            completed.append(job.name)
            if len(completed) == 1:
                self.opts.blasto = self.opts.spec = 0
                queue.configure(self.opts)
            if len(completed) == 3:
                (self.state / "STOP").touch()

        with patch.object(queue, "execute", side_effect=fake), \
                patch.object(queue, "preflight", return_value=set(queue.SCOPES)):
            queue.dispatch(self.opts, self.tasks, "base", self.base, self.states)
            self.assertEqual(completed, ["BLASTO-001", "AI-003", "AI-006"])
            (self.state / "STOP").unlink()
            self.opts.spec, self.opts.limit = 1, 1
            queue.configure(self.opts)
            queue.dispatch(self.opts, self.tasks, "base", self.base, self.states)
            self.assertEqual(completed[-1], "SPEC-002")
            self.assertEqual(queue.describe(self.state, self.tasks)["waiting"], 46)

    def test_increase_limit_during_active_work(self):
        self.opts.jobs = 1
        self.opts.limit = 2
        queue.configure(self.opts)
        second_started = threading.Event()

        def fake(job, text, timeout):
            if job.name == "BLASTO-001":
                self.opts.jobs = 2
                queue.configure(self.opts)
                self.assertTrue(second_started.wait(8))
            else:
                self.assertEqual(job.name, "SPEC-002")
                second_started.set()

        with patch.object(queue, "execute", side_effect=fake), \
                patch.object(queue, "preflight", return_value=set(queue.SCOPES)):
            queue.dispatch(self.opts, self.tasks, "base", self.base, self.states)
        self.assertTrue(second_started.is_set())

    def test_bad_declarations_and_closed_stream(self):
        text = (Path(__file__).resolve().parents[2] / "docs/handoffs/PRIORITIES.md").read_text()
        self.assertIn("AI", queue.switches(text))
        for bad in (text + "\n## AI\nACTIVE\n", text.replace("## SPEC", "## NO"),
                    text.replace("| Merges |", "| Other |"), text + "\n| Packages | ACTIVE |\n"):
            with self.assertRaises(ValueError):
                queue.switches(bad)
        self.states["AI"] = "PAUSED"
        for name in ("codex/stream-spec", "codex/stream-spec-new"):
            with patch.object(queue, "output", side_effect=[
                '{"protected":true,"commit":{"sha":"x"}}', json.dumps([{"head": {"ref": name}}])]):
                self.assertEqual(queue.preflight("x", self.states), {"BLASTO"})
        with patch.object(queue, "output", return_value='{"protected":true,"commit":{"sha":"y"}}'):
            with self.assertRaises(ValueError):
                queue.preflight("x", self.states)
        self.states["COORDINATOR"] = "PAUSED"
        with self.assertRaises(ValueError):
            queue.preflight("x", self.states)

    def test_stop_after_failure(self):
        self.opts.jobs = 1
        queue.configure(self.opts)
        with patch.object(queue, "preflight", return_value={"AI"}), \
                patch.object(queue, "execute", side_effect=subprocess.TimeoutExpired("codex", 1)) as call:
            self.assertTrue(queue.dispatch(self.opts, self.tasks, "s", self.base, self.states))
            self.assertEqual(call.call_count, 1)
        self.assertEqual(queue.describe(self.state, self.tasks)["blocked"], 1)

    def test_scope_and_patch(self):
        job = self.state / "BLASTO-001"
        work = job / "work"
        (self.base / "src").mkdir()
        (self.base / "src/foo.rs").write_text("old\n")
        shutil.copytree(self.base, work)
        for path in ("src/spec.rs", "tests/spec_cli.rs", "AGENTS.md", "ai/test.mjs",
                     "docs/handoffs/PRIORITIES.md", "src/.env", "src/AGENTS.md"):
            file = work / path
            file.parent.mkdir(exist_ok=True, parents=True)
            file.write_text("candidate")
            with self.assertRaises(ValueError):
                queue.patch(job, self.base, "BLASTO")
            file.unlink()
        link = work / "src/copy.rs"
        link.symlink_to("foo.rs")
        with self.assertRaises(ValueError):
            queue.patch(job, self.base, "BLASTO")
        link.unlink()
        (work / "src/foo.rs").write_text("new\n")
        self.assertEqual(queue.patch(job, self.base, "BLASTO"), ["src/foo.rs"])
        self.assertIn("+new", (job / "change.patch").read_text())
        self.assertEqual((self.base / "src/foo.rs").read_text(), "old\n")

    def test_overlap_and_unfinished(self):
        for name in ["AI-003", "AI-006"]:
            d = self.state / name
            d.mkdir()
            queue.save(d / "result.json", {"status": "review", "files": ["ai/one.mjs"]})
        (self.state / "SPEC-002").mkdir()
        with contextlib.redirect_stdout(self.log):
            self.assertEqual(queue.describe(self.state, self.tasks)["unfinished"], 1)
        self.assertIn("Check overlap ai/one.mjs AI-003 AI-006", self.log.getvalue())

    def test_no_implicit_launch(self):
        for cmd in (["plan"], ["run"], ["set", "--spec", "0"]):
            argv = ["run.py", *cmd, "--state", str(self.state)]
            with patch.object(sys, "argv", argv), patch.object(queue, "run") as worker:
                with contextlib.redirect_stdout(self.log):
                    queue.main()
                worker.assert_not_called()
        self.assertEqual(queue.read_caps(self.state)["jobs"], 3)
        self.assertEqual(queue.read_caps(self.state)["spec"], 0)
        with patch.object(sys, "argv", ["run.py", "run", "--e"]), \
                contextlib.redirect_stderr(self.log), self.assertRaises(SystemExit):
            queue.main()

    def test_no_secrets_in_worker_environment(self):
        with patch.dict("os.environ", {"OPENAI_API_KEY": "canary", "GH_TOKEN": "canary"}):
            self.assertNotIn("canary", queue.clean_env().values())

    def test_runner_lock(self):
        with (self.state / "lock").open("a") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            with patch.object(queue, "output", side_effect=[
                b"a" * 40, queue.CATALOG.read_bytes(), Path(queue.__file__).read_bytes(),
                (Path("docs/handoffs/PRIORITIES.md")).read_bytes()
            ]), self.assertRaises(BlockingIOError):
                queue.run(self.opts, self.tasks)


if __name__ == "__main__":
    unittest.main()
