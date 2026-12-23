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
        launcher = patch.object(queue, "launch")
        self.launch = launcher.start()
        self.addCleanup(launcher.stop)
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
        for n in (-1, 13, True, None):
            with self.assertRaises(ValueError):
                queue.validate_caps(dict(limits, blasto=n))
        queue.validate_caps(dict(limits, jobs=12, blasto=12))

    def test_live_controls_and_resume(self):
        completed = []
        self.opts.jobs = 1
        self.opts.limit = 4
        queue.configure(self.opts)

        def fake(job, text, timeout, child):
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

        def fake(job, text, timeout, child):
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
                queue.patch(job, self.base)
            file.unlink()
        link = work / "src/copy.rs"
        link.symlink_to("foo.rs")
        with self.assertRaises(ValueError):
            queue.patch(job, self.base)
        link.unlink()
        (work / "src/job_001.rs").write_text("new\n")
        self.assertEqual(queue.patch(job, self.base), ["src/job_001.rs"])
        self.assertIn("+new", (job / "change.patch").read_text())
        self.assertEqual((self.base / "src/foo.rs").read_text(), "old\n")

    def test_diff_uses_only_validated_bytes(self):
        (self.base / "ai").mkdir()
        (self.base / "ai/test.mjs").write_text("keep\n")
        job = self.state / "AI-003"
        work = job / "work"
        shutil.copytree(self.base, work)
        addition = work / "ai/job_003.mjs"
        addition.write_text("validated\n")
        inventory = queue.inventory

        def late_edit(root):
            contents = inventory(root)
            if root == work:
                (work / "ai/test.mjs").write_text("changed later\n")
                addition.write_text("new bytes\n")
            return contents
        with patch.object(queue, "inventory", side_effect=late_edit):
            self.assertEqual(queue.patch(job, self.base), ["ai/job_003.mjs"])
        change = (job / "change.patch").read_text()
        self.assertIn("+validated", change)
        self.assertNotIn("test.mjs", change)
        self.assertNotIn("new bytes", change)

    def test_existing_files_are_immutable_in_every_stream(self):
        for key, path in [("BLASTO-001", "tests/cli.rs"), ("SPEC-002", "tests/spec_cli.rs"),
                          ("AI-003", "ai/test-tour.mjs"), ("BLASTO-004", "src/backend.rs"),
                          ("SPEC-005", "spec/changes.test.mjs"), ("AI-006", "ai/job_006.mjs")]:
            with self.subTest(path=path):
                job = self.state / key
                (self.base / path).parent.mkdir(parents=True, exist_ok=True)
                (self.base / path).write_text("original tests")
                shutil.copytree(self.base, job / "work")
                (job / "work" / path).write_text("changed tests")
                with self.assertRaisesRegex(ValueError, "Existing file"):
                    queue.patch(job, self.base)
                self.assertFalse((job / "change.patch").exists())

    def test_pause_before_launch_does_not_reserve_a_job(self):
        self.opts.limit = 1
        copy = shutil.copytree
        for pause in ("jobs", "ai", "STOP"):
            with self.subTest(pause=pause):
                def pause_while_copying(*args):
                    result = copy(*args)
                    if pause == "STOP":
                        (self.state / "STOP").touch()
                    else:
                        setattr(self.opts, pause, 0)
                        queue.configure(self.opts)
                    return result
                with patch.object(queue, "preflight", return_value={"AI"}), \
                        patch.object(shutil, "copytree", side_effect=pause_while_copying):
                    queue.dispatch(self.opts, self.tasks, "sha", self.base, self.states)
                self.launch.assert_not_called()
                self.assertEqual(queue.describe(self.state, self.tasks)["waiting"], 50)
                (self.state / "STOP").unlink(missing_ok=True)
                self.opts.jobs = self.opts.ai = 1
                queue.configure(self.opts)
        with patch.object(queue, "preflight", return_value={"AI"}), patch.object(queue, "execute"):
            queue.dispatch(self.opts, self.tasks, "sha", self.base, self.states)
        self.launch.assert_called_once_with(self.state / "AI-003")

    def test_main_changes_during_copy(self):
        self.opts.limit = 1

        def github(*args):
            if args[-1].endswith("/branches/main"):
                sha = "new" if copy.called else "base"
                return json.dumps({"protected": True, "commit": {"sha": sha}})
            return "[]"

        with patch.object(shutil, "copytree", wraps=shutil.copytree) as copy, \
                patch.object(queue, "output", side_effect=github), patch.object(queue, "execute"):
            with self.assertRaisesRegex(queue.QueueError, "protected main"):
                queue.dispatch(self.opts, self.tasks, "base", self.base, self.states)
        self.launch.assert_not_called()
        self.assertFalse((self.state / "BLASTO-001").exists())

    def test_stream_pr_during_copy_leaves_job_waiting(self):
        self.opts.limit = 1

        def github(*args):
            if args[-1].endswith("/branches/main"):
                return '{"protected":true,"commit":{"sha":"base"}}'
            return '[{"head":{"ref":"codex/stream-blasto"}}]' if copy.called else "[]"

        with patch.object(shutil, "copytree", wraps=shutil.copytree) as copy, \
                patch.object(queue, "output", side_effect=github), patch.object(queue, "execute"):
            queue.dispatch(self.opts, self.tasks, "base", self.base, self.states)
        self.launch.assert_called_once_with(self.state / "SPEC-002")
        self.assertFalse((self.state / "BLASTO-001").exists())

    def test_coordinator_pr_blocks_remaining_slots(self):
        self.opts.limit = 3

        def github(*args):
            if args[-1].endswith("/branches/main"):
                return '{"protected":true,"commit":{"sha":"base"}}'
            return '[{"head":{"ref":"codex/coord-review"}}]' if self.launch.called else "[]"

        with patch.object(queue, "output", side_effect=github), patch.object(queue, "execute"):
            queue.dispatch(self.opts, self.tasks, "base", self.base, self.states)
        self.launch.assert_called_once_with(self.state / "BLASTO-001")
        self.assertEqual(queue.describe(self.state, self.tasks)["waiting"], 49)

    def test_concurrent_set_wins_over_first_run(self):
        self.opts.jobs = 0
        queue.configure(self.opts)
        self.opts.jobs = 3
        self.assertEqual(queue.configure(self.opts, initial=True)["jobs"], 0)
        self.assertEqual(queue.read_caps(self.state)["jobs"], 0)

    def test_stop_during_preflight(self):
        def stop(*args):
            (self.state / "STOP").touch()
            return set(queue.SCOPES)
        with patch.object(queue, "preflight", side_effect=stop):
            self.assertTrue(queue.dispatch(self.opts, self.tasks, "sha", self.base, self.states))
        self.launch.assert_not_called()

    def test_recover_interrupted_settings_write(self):
        (self.state / "limits.tmp").write_text("{")
        self.opts.jobs = 0
        self.assertEqual(queue.configure(self.opts)["jobs"], 0)
        (self.state / "limits.json").unlink()
        self.opts.ai = None
        with self.assertRaisesRegex(ValueError, "Missing limits"):
            queue.configure(self.opts)
        self.opts.ai = 1
        self.assertEqual(queue.configure(self.opts)["jobs"], 0)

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


    def test_launch_model_and_proxy_env(self):
        source = Path(queue.__file__).read_text()
        self.assertIn('"--model", "gpt-6.3-astra"', source)
        self.assertIn('model_reasoning_effort="ultra"', source)
        self.assertNotIn('service_tier', source)
        self.assertIn('"HTTPS_PROXY"', source)

    def test_wave2_ids_and_destinations(self):
        extra = queue.wave2()
        self.assertEqual(len(extra), 100)
        numbers = sorted(int(k.split("-")[1]) for k in extra)
        self.assertEqual(numbers, list(range(101, 201)))
        for role, count in zip(queue.SCOPES, (40, 30, 30)):
            self.assertEqual(sum(k.startswith(role) for k in extra), count)
        self.assertFalse(set(extra) & set(queue.catalog(100)))
        self.assertFalse({t for t in extra.values()} & set(queue.catalog(100).values()))
        self.assertIn("ai/job_104.mjs", queue.destinations("AI-104"))
        self.assertIn("examples/job_101.blasto", queue.destinations("BLASTO-101"))
        self.assertIn("spec/job_200.py", queue.destinations("SPEC-200"))
        self.assertEqual(queue.known_catalogs(), [queue.catalog(100), {**queue.catalog(100), **extra}])

    def test_wave2_job_writes_only_its_own_numbered_file(self):
        job = self.state / "AI-104"
        (self.base / "ai").mkdir()
        (self.base / "ai/job_004.mjs").write_text("wave 1\n")
        shutil.copytree(self.base, job / "work")
        (job / "work/ai/job_004.mjs").write_text("changed\n")
        with self.assertRaisesRegex(ValueError, "Existing file"):
            queue.patch(job, self.base)
        (job / "work/ai/job_004.mjs").write_text("wave 1\n")
        (job / "work/ai/job_104.mjs").write_text("wave 2\n")
        self.assertEqual(queue.patch(job, self.base), ["ai/job_104.mjs"])

    def test_status_accepts_wave1_and_wave1_plus_wave2(self):
        for tasks in queue.known_catalogs():
            (self.state / "queue.json").write_text(json.dumps(dict(base="0" * 40, tasks=tasks)))
            done = subprocess.run([sys.executable, "-B", queue.__file__, "status", "--state", str(self.state)],
                                  capture_output=True, text=True, timeout=30)
            self.assertEqual(done.returncode, 0, done.stderr)
        broken = dict(queue.catalog(100))
        broken["AI-104"] = "x" * 60
        (self.state / "queue.json").write_text(json.dumps(dict(base="0" * 40, tasks=broken)))
        done = subprocess.run([sys.executable, "-B", queue.__file__, "status", "--state", str(self.state)],
                              capture_output=True, text=True, timeout=30)
        self.assertNotEqual(done.returncode, 0)

if __name__ == "__main__":
    unittest.main()
