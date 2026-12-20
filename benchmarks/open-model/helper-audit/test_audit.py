"""Offline regression tests against a local source build of Blasto."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import audit

HERE = Path(__file__).resolve().parent
BLASTO = HERE.parents[2] / "target/release/blasto"
EXAMPLE = HERE / "test-only.blasto"


class HelperAudit(unittest.TestCase):
    def setUp(self):
        work = tempfile.TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.source = Path(work.name) / "answer file.blasto"

    def run_audit(self, source, helper):
        self.source.write_text(source, encoding="utf-8")
        return subprocess.run(
            [sys.executable, "-I", HERE / "audit.py", "--blasto", BLASTO,
             "--helper", helper, self.source],
            capture_output=True, timeout=40,
        )

    def check_status(self, source, status, helper="area"):
        result = self.run_audit(source, helper)
        self.assertEqual(result.returncode, 0 if status == "reachable" else 1, result.stderr)
        report = json.loads(result.stdout)
        self.assertEqual(report["helper"], helper)
        self.assertEqual(report["status"], status)
        self.assertEqual(self.source.read_text(encoding="utf-8"), source)
        return report

    def test_same_output_different_calls(self):
        # Only run our fixed, reviewed example and its direct-call control.
        task = next(t for t in json.loads((HERE.parent / "cards-writing.json").read_bytes())
                    if t["id"] == "tiles")
        example = EXAMPLE.read_text(encoding="utf-8")
        control = example.replace("console.log(rows * columns)", "console.log(area(rows, columns))")
        for source, status in [(example, "test-only"), (control, "reachable")]:
            with self.subTest(status=status):
                report = self.check_status(source, status, task["helper"])
                self.assertEqual(report["tests"], [1])
                program = self.source.with_suffix(".exe")
                subprocess.run([BLASTO, "build", self.source, "-o", program],
                               check=True, capture_output=True, timeout=30)
                for args, expected in task["cases"]:
                    output = subprocess.check_output([program, *args], timeout=5)
                    self.assertEqual(output, (expected + "\n").encode())

    def test_indirect_main_and_test(self):
        source = """function area(n: u32): u32 { return n * n; }
function square(n: u32): u32 { return area(n); }
test(9 === square(3));
"""
        test_only = self.check_status(source + "function main(): void { console.log(9); }", "test-only")
        self.assertEqual(test_only["callers"], ["square"])
        both = self.check_status(source + "function main(): void { console.log(square(3)); }", "reachable")
        self.assertEqual(both["callers"], ["square", "main"])

    def test_unused_despite_dead_caller_comments_and_strings(self):
        self.check_status("""/// test(area(3) === 9);
function area(n: u32): u32 { return n * n; }
function dead(): u32 { return area(3); }
function main(): void { console.log("area(3)"); } // area(3)
""", "unused")

    def test_exact_name(self):
        source = "function cart.area(): u32 { return 9; } function main(): void { console.log(cart.area()); }"
        self.check_status(source, "reachable", "cart.area")
        self.check_status(source, "missing")

    def test_call_in_skipped_branch_is_statically_reachable(self):
        self.check_status("""function area(): u32 { return 9; }
function main(): void { console.log(false ? area() : 9); }
""", "reachable")

    def test_invalid_program_is_an_error(self):
        result = self.run_audit("function main(): void { console.log( }", "area")
        self.assertEqual(result.returncode, 2)
        self.assertEqual(result.stdout, b"")
        self.assertIn(b"blasto doc failed", result.stderr)

    @patch("audit.subprocess.run")
    def test_audit_only_requests_docs(self, run):
        run.return_value = subprocess.CompletedProcess([], 0, b"not JSON")
        with self.assertRaisesRegex(ValueError, "valid JSON"):
            audit.audit(BLASTO, self.source, "area")
        run.assert_called_once()
        self.assertEqual(run.call_args.args[0],
                         [BLASTO, "doc", self.source, "--affected", "area", "--json"])

    @patch("audit.subprocess.run")
    def test_bad_compiler_reports_never_pass(self, run):
        valid = {"ok": True, "schema": "blasto.affected.v1", "function": "area",
                 "callers": [{"name": "main", "line": 2}], "tests": []}
        for code, change in [(1, {}), (0, {"ok": False}), (0, {"schema": "blasto.doc.v1"}),
                             (0, {"function": "other"}), (0, {"callers": ["main"]}),
                             (0, {"tests": None})]:
            with self.subTest(code=code, change=change):
                run.return_value = subprocess.CompletedProcess([], code, json.dumps(valid | change))
                with self.assertRaises(ValueError):
                    audit.audit(BLASTO, self.source, "area")


if __name__ == "__main__":
    unittest.main()
