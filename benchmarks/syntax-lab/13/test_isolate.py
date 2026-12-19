"""Offline checks with a trusted hello-world helper. Set RUSTC_SYSROOT first."""

from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from isolate import _bind, _run, evaluate


class Isolation(unittest.TestCase):
    def test_review_required(self):
        with self.assertRaises(ValueError):
            evaluate(None, "", [], reviewed=False)

    def test_empty_namespace(self):
        # Check actual isolation without a network request. Only a trusted
        # probe gets a shell. Production inputs are passed as argv.
        script = """
        set -eu
        for dir in /workspace /home /root /etc /run; do
            test ! -e "$dir"
        done
        test "$HOME" = /tmp
        test -z "${HTTP_PROXY-}${HTTPS_PROXY-}"
        test "$(ulimit -t)" = 15
        test "$(ulimit -n)" = 128
        while read -r name rest; do
            case "$name" in *:) test "$name" = lo: ;; esac
        done < /proc/net/dev
        echo hello > /tmp/hello
        """
        result = _run(_bind("/usr/bin/dash", "/probe"), ["/probe", "-c", script])
        self.assertEqual(result, {"status": 0, "stdout": "", "stderr": ""})

    def test_both_targets(self):
        code = ('fn hello(s: str) -> str !pure { s }\n'
                'test hello("Hi!") == "Hi!"\n'
                'fn main(name: str) { print(hello(name)) }')
        cli = Path(__file__).resolve().parents[3] / "target/release/blasto"
        result = evaluate(cli, code, [["Hi!"], ["♥ "]], reviewed=True, helper="hello")
        self.assertEqual(result["affected"]["direct_callers"], ["main"])
        for target in ("native", "wasi"):
            self.assertEqual(result[target], {
                "build": True, "tests": True,
                "runs": [{"status": 0, "stdout": text + "\n", "stderr": ""}
                         for text in ["Hi!", "♥ "]],
            })
        failed = evaluate(cli, code.replace(" ->", ":"), [[]], reviewed=True, suggest=True)
        self.assertFalse(failed["check"]["ok"])
        for target in ("native", "wasi"):
            self.assertEqual(failed[target], {"build": False, "tests": None, "runs": []})


if __name__ == "__main__":
    unittest.main()
