"""Local Docker checks with reviewed, trusted sources. No model required."""

from pathlib import Path
import unittest

from isolate import run


class IsolationTests(unittest.TestCase):
    def test_boundaries(self):
        probe = """
import os, resource, socket
from pathlib import Path
assert os.getuid() != 0
assert not Path("/workspace").exists()
assert not Path("/var/run/docker.sock").exists()
assert set(os.environ) == {"PATH", "HOME", "LANG", "NODE_OPTIONS"}
assert [name for _, name in socket.if_nameindex()] == ["lo"]
assert not os.access("/usr/tools/bin/blasto", os.W_OK)
assert not os.access("probe.py", os.W_OK)
assert resource.getrlimit(resource.RLIMIT_NPROC) == (48, 48)
assert resource.getrlimit(resource.RLIMIT_AS) == (1536 << 20,) * 2
print(os.getuid(), os.access(".", os.W_OK))
"""
        cmd = ["python3", "-I", "probe.py"]
        check = run({"probe.py": probe}, [cmd], [cmd, cmd])
        rows = check["builds"] + check["runs"]
        self.assertTrue(all(row["status"] == 0 for row in rows), rows)
        self.assertEqual([row["out"] for row in rows],
                         ["10001 True\n", "10002 False\n", "10003 False\n"])

    def test_output_and_timeout(self):
        commands = [r'print("ok\r")', r'import os; os.write(1, b"\xff")',
                    'print("x" * 70000)', 'import time; time.sleep(9)']
        rows = run({}, [], [["python3", "-I", "-c", cmd] for cmd in commands])["runs"]
        self.assertEqual(rows[0]["out"], "ok\r\n")
        self.assertEqual([row["status"] for row in rows], [0, 125, 125, 124])

    def test_typescript_rejection(self):
        result = run({"bad.ts": 'const n: number = "3"'}, [
            ["tsc", "--strict", "--noEmitOnError", "bad.ts"]], [["node", "bad.js"]])
        self.assertIn("TS2322", result["builds"][0]["out"])
        self.assertNotEqual(result["builds"][0]["status"], 0)
        self.assertEqual(result["runs"], [])

    def test_runtimes(self):
        root = Path(__file__).resolve().parents[3]
        files = {"hello.blasto": (root / "examples/hello.blasto").read_text(),
                 "wasi.mjs": (root / "tests/wasi.mjs").read_text(),
                 "example.rs": 'fn main() { println!("Hello, Blasto!"); }',
                 "example.ts": 'const s: string = "Hello, Blasto!"; console.log(s)',
                 "example.py": 'print("Hello, Blasto!")'}
        builds = [["blasto", "build", "hello.blasto", "-o", "hello"],
                  ["blasto", "build", "hello.blasto", "--target", "wasm32-wasip1", "-o", "hello.wasm"],
                  ["rustc", "example.rs"], ["tsc", "--strict", "--noEmitOnError", "example.ts"],
                  ["python3", "-I", "-m", "py_compile", "example.py"]]
        runs = [["./hello"], ["node", "--no-warnings", "wasi.mjs", "hello.wasm"],
                ["./example"], ["node", "example.js"], ["python3", "-I", "example.py"]]
        result = run(files, builds, runs)
        self.assertEqual([item["status"] for item in result["builds"]], [0] * 5, result)
        self.assertEqual(result["runs"], [dict(status=0, out="Hello, Blasto!\n", err="")] * 5)


if __name__ == "__main__":
    unittest.main()
