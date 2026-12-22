"""Offline transport tests. Only a temporary fake codex can run."""
from contextlib import redirect_stderr, redirect_stdout
import io
import os
from pathlib import Path
import sys
import tempfile
import time
from types import ModuleType
import unittest
from unittest.mock import patch


source = Path(__file__).resolve().with_name("meter.py")
meter = ModuleType("meter")
exec(compile(source.read_bytes(), str(source), "exec"), meter.__dict__)


FAKE = r'''
import json
import os
from pathlib import Path
import sys
import time

assert sys.argv[1:] == ["app-server", "--listen", "stdio://"]
assert set(os.environ) <= {"HOME", "PATH", "LANG", "LC_CTYPE"}
assert Path.cwd() == Path.home() / "safe directory"
assert os.path.samestat(os.fstat(2), os.stat(os.devnull))
assert os.getpgrp() == os.getpid()
Path("pid").write_text(str(os.getpid()))
mode = Path("mode").read_text()
print("private CLI diagnostics", file=sys.stderr, flush=True)

first = json.loads(input())
assert first["method"] == "initialize" and first["id"] == 1
assert first["params"]["clientInfo"]["name"] and first["params"]["clientInfo"]["version"]
if mode == "init-error":
    print('{"id":1,"error":{"message":"private"}}', flush=True)
    sys.exit()
if mode == "bad-init":
    print('{"id":1,"result":{}}', flush=True)
    sys.exit()
print('{"method":"warning","params":{"message":"private"}}')
init = dict(userAgent="fake", codexHome="/tmp/fake", platformFamily="unix", platformOs="linux")
print(json.dumps({"id": 1, "result": init}), flush=True)
assert json.loads(input()) == {"method": "initialized"}
assert json.loads(input()) == {
    "method": "account/rateLimits/read", "id": 2,
    "params": {"excludeResetCreditDetails": True, "supportsLunaReserve": False},
}
if mode == "timeout":
    print('{"id":', end="", flush=True)
    time.sleep(30)
elif mode == "too-long":
    print("x" * 300000, end="", flush=True)
    time.sleep(30)
elif mode == "flood":
    print('{"method":"warning"}\n' * 500, end="", flush=True)
    time.sleep(30)
elif mode == "eof":
    sys.exit()
elif mode == "invalid-utf8":
    os.write(1, b'\xff\n')
elif mode in ("ok", "nonzero", "shutdown"):
    data = {"rateLimits": {"primary": {"usedPercent": 10}},
            "ordinaryUsageAllowed": True, "accountId": "private"}
    print('{"method":"account/rateLimits/updated","params":{}}')
    reply = json.dumps({"id": 2, "result": data})
    print(reply[:9], end="", flush=True)
    time.sleep(0.01)
    print(reply[9:], flush=True)
    assert sys.stdin.read() == ""
    if mode == "shutdown":
        time.sleep(30)
    sys.exit(7 if mode == "nonzero" else 0)
else:
    print(mode, flush=True)
'''


class MeterTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        home = Path(tmp.name).resolve()
        self.cwd = home / "safe directory"
        self.cwd.mkdir()
        tools = home / "tools"
        tools.mkdir()
        fake = tools / "codex"
        fake.write_text(f"#!{sys.executable} -I\n" + FAKE)
        fake.chmod(0o700)
        self.env = {"HOME": str(home), "PATH": str(tools), "EXTRA": "private"}
        # Even a regression to inherited PATH or HOME must stay inside the fixture.
        self.enterContext(patch.dict(os.environ, self.env, clear=True))
        self.out = self.enterContext(redirect_stdout(io.StringIO()))
        self.err = self.enterContext(redirect_stderr(io.StringIO()))

    def tearDown(self):
        self.assertEqual(self.out.getvalue(), "")
        self.assertEqual(self.err.getvalue(), "")

    def read(self, mode):
        (self.cwd / "mode").write_text(mode)
        return meter.read_limits(self.env, self.cwd)

    def unavailable(self, function, *args):
        with self.assertRaises(ValueError) as exc:
            function(*args)
        self.assertEqual(str(exc.exception), "Codex usage unavailable.")
        self.assertIsNone(exc.exception.__cause__)
        self.assertIsNone(exc.exception.__context__)

    def test_one_read_ignores_notifications_and_returns_raw_result(self):
        self.assertEqual(self.read("ok"), {
            "rateLimits": {"primary": {"usedPercent": 10}},
            "ordinaryUsageAllowed": True, "accountId": "private",
        })

    def test_failures_reveal_no_output_or_error_details(self):
        for mode in (
            "init-error", "bad-init", "invalid-utf8", "eof", "nonzero", "{private", "[]",
            '{"id":2,"error":{"message":"private"}}',
            '{"id":2,"error":{},"result":{"rateLimits":{}}}',
            '{"id":2,"method":"private","result":{"rateLimits":{}}}',
            '{"id":1,"result":{"rateLimits":{}}}',
            '{"id":2.0,"result":{"rateLimits":{}}}',
            '{"id":2,"result":[]}',
            '{"id":2,"result":{"rateLimits":null}}',
            '{"id":2,"result":{"rateLimits":{},"rateLimits":{}}}',
            '{"id":2,"result":{"rateLimits":{},"extra":NaN}}',
            '{"id":2,"result":{"rateLimits":{},"extra":1e500}}',
        ):
            with self.subTest(mode=mode):
                self.unavailable(self.read, mode)

    def test_missing_cli_invalid_paths_and_env(self):
        for env, cwd in (
            ({}, self.cwd), (self.env, "."), (self.env, self.cwd / "missing"),
            (dict(self.env, HOME="."), self.cwd),
            (dict(self.env, PATH=str(self.cwd)), self.cwd),
            (dict(self.env, PATH=":" + self.env["PATH"]), self.cwd),
        ):
            with self.subTest(env=env, cwd=cwd):
                self.unavailable(meter.read_limits, env, cwd)
        self.assertFalse((self.cwd / "pid").exists())

    def test_bounds_and_child_cleanup(self):
        for mode in ("timeout", "too-long", "flood", "shutdown"):
            with self.subTest(mode=mode):
                (self.cwd / "pid").unlink(missing_ok=True)
                start = time.monotonic()
                with patch.object(meter, "_READ_SECONDS", 1 if mode == "timeout" else 10):
                    self.unavailable(self.read, mode)
                self.assertLess(time.monotonic() - start, 4)
                pid = int((self.cwd / "pid").read_text())
                with self.assertRaises(ProcessLookupError):
                    os.kill(pid, 0)


if __name__ == "__main__":
    unittest.main()
