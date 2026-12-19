"""Test isolation gates without Docker, compilation, model calls or replies."""
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import isolate


class IsolationTests(unittest.TestCase):
    def test_oversize_source_rejected_before_start(self):
        with patch.object(isolate, "_command") as command, self.assertRaises(ValueError):
            with isolate.sandbox(None, "é" * 131073):
                self.fail("Unexpected start")
        command.assert_not_called()

    def test_worker_must_confirm_isolation_before_receiving_source(self):
        with patch.object(isolate, "_command", return_value=["docker"]), \
             patch.object(isolate, "_receive", return_value="unready"), \
             patch.object(isolate.subprocess, "Popen") as spawn:
            with self.assertRaisesRegex(RuntimeError, "Isolation check failed"):
                with isolate.sandbox(None, "withheld"):
                    self.fail("Unexpected worker")
            worker = spawn.return_value.__enter__.return_value
            worker.stdin.write.assert_not_called()
            self.assertEqual(set(spawn.call_args.kwargs["env"]), {"HOME", "PATH"})

    def test_oversize_worker_message_is_an_error(self):
        with patch.object(isolate.select, "select", return_value=([1], [], [])), \
             patch.object(isolate.os, "read", return_value=b" " * 65536), \
             patch.object(isolate.subprocess, "Popen") as spawn:
            with self.assertRaisesRegex(RuntimeError, "Oversize worker response"):
                isolate._receive(spawn.return_value, 1)


if __name__ == "__main__":
    unittest.main()
