"""Offline policy checks. Set SYNTAX07_IMAGE to include trusted container smoke tests."""
import os
from pathlib import Path
import subprocess
import sys
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from isolate import run_reviewed

IMAGE = os.getenv("SYNTAX07_IMAGE")
STUB = "sha256:" + "1" * 64


class PolicyTests(unittest.TestCase):
    @patch("subprocess.check_output")
    def test_offline_without_mounts_or_inherited_credentials(self, call):
        call.return_value = b"{}"
        with patch.dict(os.environ, {"BLASTO_REMOTE_KEY": "secret", "DOCKER_HOST": "tcp://bad"}):
            run_reviewed("reviewed source", [[]], image=STUB)
        command = call.call_args.args[0]
        options = call.call_args.kwargs
        self.assertEqual(set(options["env"]), {"PATH", "HOME"})
        self.assertGreater(options["timeout"], 0)
        self.assertNotIn("reviewed source", str(command))
        self.assertIn(b"reviewed source", options["input"])
        self.assertFalse(any(x.startswith(("--mount", "--volume", "-v")) for x in command))
        for option in ("--host=unix:///var/run/docker.sock", "--pull=never", "--network=none",
                       "--read-only", "--user=65532:65532", "--cap-drop=ALL", "--rm",
                       "--security-opt=no-new-privileges", "--ulimit=nproc=128", "--ulimit=cpu=15"):
            self.assertIn(option, command)

    @patch("subprocess.check_output")
    def test_fail_closed(self, call):
        for image, source in (("latest", "reviewed"), (STUB, "x" * 65536)):
            with self.assertRaises(ValueError):
                run_reviewed(source, [[]], image=image)
        call.assert_not_called()
        call.side_effect = subprocess.TimeoutExpired("docker", 90)
        with self.assertRaises(subprocess.TimeoutExpired):
            run_reviewed("reviewed", [[]], image=STUB)
        call.assert_called_once()


@unittest.skipUnless(IMAGE, "set SYNTAX07_IMAGE for disposable Docker runs")
class ContainerTests(unittest.TestCase):
    def test_compiler_and_targets(self):
        source = (HERE.parents[2] / "examples" / "steps.blasto").read_text()
        report = run_reviewed(source, [[]], image=IMAGE)
        self.assertTrue(report["check"])
        self.assertIsNone(report["error"])
        self.assertEqual({x["name"] for x in report["functions"]}, {"main", "blocks"})
        for target in ("native", "wasi"):
            self.assertEqual(report[target], {"build": True, "runs": [{"exit": 0, "out": "6\n"}]})

    def test_bad_source_never_runs(self):
        report = run_reviewed("fn main() {\n    print(undefined_name)\n}\n", [[]], image=IMAGE)
        self.assertFalse(report["check"])
        self.assertEqual(report["error"], "compile")
        for target in ("native", "wasi"):
            self.assertEqual(report[target], {"build": False, "runs": []})


if __name__ == "__main__":
    unittest.main()
