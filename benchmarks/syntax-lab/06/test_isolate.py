"""Run offline on Linux with the release CLI, Rust, WASI, Node 22+ and bubblewrap."""
import json
import os
from pathlib import Path
import subprocess
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
from isolate import ROOT, Sandbox


class Isolation(unittest.TestCase):
    @patch.dict(os.environ, {"SYNTAX06_CANARY": "hidden"})
    def test_private_runtime(self):
        probe = r"""
            const fs = require("node:fs");
            const assert = require("node:assert/strict");
            assert.deepEqual(Object.keys(process.env).sort(), ["HOME", "PATH", "PWD"]);
            for (const path of process.argv.slice(1))
                assert.equal(fs.existsSync(path), false, path);
            assert.match(fs.readFileSync("/proc/net/dev", "utf8"), /\blo:/);
            assert.equal(fs.readFileSync("/proc/net/dev", "utf8").trim().split("\n").length, 3);
            assert.throws(() => fs.writeFileSync("main.blasto", "replacement"));
            assert.match(fs.readFileSync("/proc/self/status", "utf8"), /CapEff:\s+0+\n/);
        """
        with Sandbox("reviewed") as box:
            result = box.run("node", "-e", probe, ROOT, Path.home(), "/run", "/rust", "/tools/blasto")
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual((box.work / "main.blasto").read_text(), "reviewed")
        self.assertFalse(box.work.exists())

    def test_limits(self):
        with Sandbox("reviewed") as box:
            with self.assertRaises(subprocess.TimeoutExpired):
                box.run("node", "-e", "while(true) {}", timeout=1)
            output = box.run("node", "-e", 'process.stdout.write("x".repeat(2000000))')
            self.assertNotEqual(output.returncode, 0)
            self.assertLessEqual(len(output.stdout), 1024 * 1024)

    def test_existing_program(self):
        with Sandbox((ROOT / "examples/tickets.blasto").read_text()) as box:
            def checked(*cmd):
                result = box.run(*cmd)
                self.assertEqual(result.returncode, 0, (cmd, result.stdout, result.stderr))
                return result.stdout

            checked("blasto", "check", "main.blasto")
            for target in [[], ["--target", "wasm32-wasip1"]]:
                name = "program.wasm" if target else "program"
                checked("blasto", "build", "main.blasto", *target, "-o", name)
                run = ["node", "--no-warnings", "wasi.mjs", name] if target else ["./program"]
                self.assertEqual(checked(*run), b"4\n")
                report = checked("blasto", "test", "main.blasto", *target, "--json")
                self.assertEqual(json.loads(report)["tests"], 2)


if __name__ == "__main__":
    unittest.main()
