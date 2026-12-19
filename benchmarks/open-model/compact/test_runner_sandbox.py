"""Inspect the runner command without starting Docker, a compiler or a model."""
import io
from pathlib import Path
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import runner_sandbox as runner


class RunnerSandbox(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        root = Path(scratch.name).resolve()
        self.rust = root / "1.88.0-x86_64-unknown-linux-gnu"
        self.wasm = self.rust / "lib/rustlib/wasm32-wasip1/lib"
        self.wasm.mkdir(parents=True)
        self.usr = root / "usr"
        self.libraries = ("lib/python3.12", "lib/x86_64-linux-gnu", "lib/gcc", "libexec/gcc")
        for library in self.libraries:
            (self.usr / library).mkdir(parents=True)
        self.blasto = root / "checkout/target/release/blasto"
        self.node = root / "node"
        self.docker = root / "docker"
        for file in (self.blasto, self.node, self.docker, self.rust / "bin/rustc"):
            file.parent.mkdir(parents=True, exist_ok=True)
            file.touch()
        (self.usr / "bin").mkdir()
        self.tools = ("prlimit", "timeout", "cc", "as", "ld")
        for name in self.tools:
            (self.usr / "bin" / name).touch()
        (self.usr / "bin/python3.12").touch()
        (self.usr / "bin/python3").symlink_to("python3.12")
        (self.usr / "bin/dash").touch()
        self.image = b"sha256:" + b"e" * 64
        self.archives = []
        executables = {"node": str(self.node), "docker": str(self.docker)}
        for mock in (patch.object(runner, "USR", self.usr),
                     patch.object(runner.subprocess, "Popen", side_effect=AssertionError),
                     patch.object(runner.subprocess, "check_output", side_effect=self.output),
                     patch.object(runner.shutil, "which", side_effect=executables.get),
                     patch.object(runner.os, "getuid", return_value=1001, create=True),
                     patch.object(runner.os, "getgid", return_value=1002, create=True)):
            mock.start()
            self.addCleanup(mock.stop)

    def output(self, command, **kwargs):
        if command == ["rustc", "--print", "sysroot"]:
            return str(self.rust)
        self.assertEqual(command, [str(self.docker), "--config=/var/empty",
                                   "--host=unix:///var/run/docker.sock", "import", "-"])
        self.assertEqual(kwargs["env"], {"PATH": "/usr/bin:/bin"})
        self.archives.append(kwargs["input"])
        return self.image + b"\n"

    def test_empty_image_imported_once(self):
        runner.sandbox(self.blasto)
        archive, = self.archives
        with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
            self.assertTrue(all(item.isdir() or item.issym() for item in tar))
            self.assertEqual({item.name: item.linkname for item in tar if item.issym()}, {
                "bin": "usr/bin", "lib": "usr/lib", "lib64": "usr/lib64",
                "usr/lib64/ld-linux-x86-64.so.2": "../lib/x86_64-linux-gnu/ld-linux-x86-64.so.2",
            })

    def test_local_offline_container(self):
        command = runner.sandbox(self.blasto)
        self.assertEqual(command[:6], [str(self.docker), "--config=/var/empty",
                                       "--host=unix:///var/run/docker.sock", "run", "--rm", "-i"])
        for flag in ("--pull=never", "--network=none", "--read-only", "--user=1001:1002",
                     "--cap-drop=ALL", "--security-opt=no-new-privileges", "--cgroupns=private",
                     "--cpus=1", "--memory=768m", "--memory-swap=768m", "--pids-limit=128",
                     "--tmpfs=/tmp:rw,exec,nosuid,nodev,size=128m,mode=1777", "--workdir=/tmp"):
            self.assertIn(flag, command)
        self.assertEqual([arg for arg in command if arg.startswith("--env")],
                         ["--env=HOME=/tmp", "--env=PATH=/tool/bin:/tools:/usr/bin:/bin"])
        entry = command.index("--entrypoint=/usr/bin/timeout")
        self.assertEqual(command[entry + 1:entry + 5], [self.image.decode(), "-k", "2s", "105s"])
        self.assertEqual(command[-4:], ["--", "/usr/bin/python3", "-IBS", "/worker.py"])

    def test_only_read_only_tool_and_driver_mounts(self):
        command = runner.sandbox(self.blasto)
        mounts = [command[i + 1] for i, flag in enumerate(command) if flag == "--mount"]
        expected = {"/tool": self.rust, "/tools/blasto": self.blasto, "/tools/node": self.node,
                    "/usr/bin/python3": self.usr / "bin/python3.12",
                    "/usr/bin/sh": self.usr / "bin/dash",
                    "/worker.py": runner.HERE / "worker.py", "/wasi.mjs": runner.ROOT / "tests/wasi.mjs"}
        expected.update({"/usr/bin/" + name: self.usr / "bin" / name for name in self.tools})
        expected.update({"/usr/" + name: self.usr / name for name in self.libraries})
        for value in mounts:
            kind, src, dst, mode, *extra = value.split(",")
            self.assertEqual((kind, mode), ("type=bind", "readonly"))
            path = Path(src.removeprefix("source="))
            self.assertEqual(extra, ["bind-recursive=disabled"] if path.is_dir() else [])
            self.assertEqual(path, expected.pop(dst.removeprefix("target=")))
        self.assertFalse(expected)

    def test_debian_system_python(self):
        (self.usr / "lib/python3.13").mkdir()
        (self.usr / "bin/python3.13").touch()
        python = self.usr / "bin/python3"
        python.unlink()
        python.symlink_to("python3.13")
        command = runner.sandbox(self.blasto)
        self.assertIn(f"type=bind,source={self.usr}/lib/python3.13,target=/usr/lib/python3.13,"
                      "readonly,bind-recursive=disabled", command)
        self.assertNotIn("python3.12", " ".join(command))

    def test_reject_unsafe_mounts_or_environment(self):
        bad = self.blasto.with_name("program,readonly=false")
        bad.touch()
        for path in (bad, self.blasto.parent):
            with self.assertRaises(ValueError):
                runner.sandbox(path)
        with patch.object(self, "image", b"node:latest"), self.assertRaises(ValueError):
            runner.sandbox(self.blasto)
        with patch.object(runner.os, "getuid", return_value=0), self.assertRaises(ValueError):
            runner.sandbox(self.blasto)
        self.wasm.rmdir()
        with self.assertRaises(ValueError):
            runner.sandbox(self.blasto)


if __name__ == "__main__":
    unittest.main()
