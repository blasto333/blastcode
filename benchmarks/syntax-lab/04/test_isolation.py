"""Offline preflight using trusted, existing examples. Requires Linux user namespaces."""
import json
from pathlib import Path
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
from isolation import _sandbox, run


class IsolationTests(unittest.TestCase):
    def test_namespace(self):
        # A fresh network namespace has only its private loopback interface.
        probe = """
            test ! -e /workspace && test ! -e /home && test ! -e /root &&
            test ! -e /etc && test ! -e "$1" && test ! -e /proc/1/root"$1" &&
            test ! -e /proc/1/root/home && test ! -w / && test -w /tmp &&
            test ! -e marker && echo isolated > marker &&
            cat /proc/net/dev
        """
        for _ in range(2):
            result = _sandbox({"/bin/sh": "/bin/sh", "/bin/cat": "/bin/cat"},
                              ["/bin/sh", "-c", probe, "probe", str(ROOT)])
            self.assertEqual(result.returncode, 0, result.stderr)
            interfaces = [line.split(b":")[0].strip() for line in result.stdout.splitlines()[2:]]
            self.assertEqual(interfaces, [b"lo"])
        env = _sandbox({"/env": "/usr/bin/env"}, ["/env"])
        self.assertEqual(env.stdout, b"PATH=/tools:/rust/bin:/bin\nPWD=/tmp\n")

    def test_runtime_output_bound(self):
        result = _sandbox({"/yes": "/usr/bin/yes"}, ["/yes"])
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(len(result.stdout), 1 << 20)

    def test_both_targets(self):
        cli = ROOT / "target/release/blasto"
        wasi = ROOT / "tests/wasi.mjs"
        memo = json.loads((ROOT / "benchmarks/open-model/blind-reading.json").read_bytes())[1]
        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            source = work / "main.blasto"
            source.write_text(memo["source"])

            def checked(*args):
                result = run(work, *args)
                self.assertEqual(result.returncode, 0, result.stderr)
                return result.stdout

            checked(cli, "check", source, "--json", "--suggest")
            checked(cli, "doc", source, "--json")
            for flags in [[], ["--target", "wasm32-wasip1"]]:
                dest = work / ("program.wasm" if flags else "program")
                checked(cli, "build", source, *flags, "-o", dest)
                command = ["node", "--no-warnings", wasi, dest] if flags else [dest]
                self.assertEqual(checked(*command, *memo["args"]), (memo["expected"] + "\n").encode())

            source.write_bytes((ROOT / "examples/browser-repair/seats.blasto").read_bytes())
            checked(cli, "doc", source, "--affected", "seats", "--json")
            checked(cli, "test", source, "--json")
            checked(cli, "test", source, "--target", "wasm32-wasip1", "--json")


if __name__ == "__main__":
    unittest.main()
