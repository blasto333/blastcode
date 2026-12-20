"""Exercise both verification boundaries offline. Never start the SDK or Docker."""
import base64
from contextlib import redirect_stdout
from io import StringIO
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import verify_teacher as teacher


def proposal(key, body):
    return dict(id=key, source=teacher.LESSONS[key]["header"] + "\n    " + body + "\n}")


PENCILS = proposal("train_pencils", "return capacity === 0 ? 0 : (children + capacity - 1) / capacity;")
BUS = proposal("train_bus", "const elapsed = minute % 15;\n    return (15 - elapsed) % 15;")
CASES = teacher.LESSONS[PENCILS["id"]]["cases"]
PASS = dict(schema=1, ok=True, tests=len(CASES), failures=[])


def encoded(value):
    return base64.b64encode(json.dumps(value).encode()).decode()


def reply(report=PASS, status=0, stderr=b""):
    data = report if isinstance(report, bytes) else json.dumps(report).encode()
    return subprocess.CompletedProcess([], status, data, stderr)


class VerifyTeacher(unittest.TestCase):
    def setUp(self):
        root = Path(self.enterContext(TemporaryDirectory()))
        self.generated = root / "generated"
        self.enterContext(patch.object(teacher, "GENERATED", self.generated))
        self.sdk = root / "blasto"
        self.sdk.touch()
        self.output = root / "output"
        self.enterContext(patch.dict(os.environ, {
            "BATCH": encoded({"programs": [PENCILS]}), "GITHUB_OUTPUT": str(self.output),
            "GITHUB_STEP_SUMMARY": str(root / "summary"),
            "GH_TOKEN": "private", "TEACHER_KEY": "private",
        }))
        self.enterContext(patch.object(sys, "argv", ["verify_teacher.py", str(self.sdk)]))
        self.enterContext(redirect_stdout(StringIO()))
        self.enterContext(patch.object(subprocess, "Popen", side_effect=AssertionError("no processes")))
        self.run_sdk = self.enterContext(patch.object(subprocess, "run", return_value=reply()))
        self.row = teacher.prepare(PENCILS["id"], PENCILS["source"])

    def test_only_trusted_tests_in_two_clean_isolated_runs(self):
        source = (PENCILS["source"] + "\n\nfunction main(children: u32, capacity: u32): void {\n"
                  "    console.log(train_pencils(children, capacity));\n}\n")
        checks = "".join(f"test(train_pencils({a}, {b}) === {want});\n" for (a, b), want in CASES)
        targets = iter([[], ["--target", "wasm32-wasip1"]])
        files = []

        def inspect(command, **options):
            folder = options["cwd"]
            path = Path(folder) / "training.blasto"
            files.append(path)
            self.assertEqual(command, [self.sdk.resolve(), "test", path, "--json", "--isolate", *next(targets)])
            self.assertEqual(options, dict(stdin=subprocess.DEVNULL, timeout=130, capture_output=True,
                                           cwd=folder, env={"PATH": os.environ["PATH"], "HOME": folder}))
            self.assertEqual(path.read_text(), source + "\n" + checks)
            return reply()

        self.run_sdk.side_effect = inspect
        teacher.main()
        self.assertEqual(len(files), 2)
        self.assertFalse(any(file.exists() for file in files))
        name, value = self.output.read_text().strip().split("=", 1)
        self.assertEqual(name, "verified")
        self.assertIn("Verified 1 of 1", Path(os.environ["GITHUB_STEP_SUMMARY"]).read_text())
        self.assertEqual(teacher.validate_verified(value), [self.row])
        self.assertEqual(self.row["source"], source)
        self.assertEqual(self.row["cases"], [[list(map(str, args)), str(want)] for args, want in CASES])
        self.assertEqual(self.run_sdk.call_count, 2)

    def test_either_target_can_veto_the_row(self):
        for bad in (reply(dict(PASS, tests=len(CASES) - 1)), reply(dict(PASS, failures=[{}])),
                    reply(dict(PASS, ok=False)), reply(dict(PASS, schema=2)),
                    reply(dict(PASS, extra=True)), reply(status=1), reply(stderr=b"warning")):
            for results in ([bad], [reply(), bad]):
                with self.subTest(bad=bad, target=len(results)):
                    self.run_sdk.side_effect = results
                    with self.assertRaisesRegex(SystemExit, "No usable"):
                        teacher.main()
                    self.assertFalse(self.output.exists())

    def test_missing_sdk_result_or_isolation_failure_aborts_even_after_a_pass(self):
        os.environ["BATCH"] = encoded({"programs": [PENCILS, BUS]})
        for failure in (b"", b"invalid", [], {"code": "isolation"}, {"code": "toolchain"}, {"code": "stale"}):
            with self.subTest(failure=failure):
                self.run_sdk.side_effect = [reply(), reply(), reply(failure, status=1)]
                with self.assertRaises(RuntimeError):
                    teacher.main()
                self.assertFalse(self.output.exists())

    def test_saved_lessons_round_trip_through_the_current_writing_gate(self):
        for file in sorted((teacher.HERE / "generated").glob("*.json")):
            with self.subTest(file=file.name):
                [row] = json.loads(file.read_bytes())
                helper, separator, _ = row["source"].partition("\n\nfunction main(")
                self.assertTrue(separator)
                self.assertEqual(teacher.prepare(file.stem, helper), row)
        self.run_sdk.assert_not_called()

    def test_counted_loops_and_early_returns_are_permitted(self):
        helper = proposal("train_laps", "if (laps === 0) return 0;\n"
                         "    let count = 0;\n"
                         "    for (let n = 1; n <= laps; n++) {\n"
                         "        if (n % 3 === 0) count++;\n"
                         "        if (n % 5 === 0) count++;\n"
                         "    }\n    return count;")
        row = teacher.prepare(helper["id"], helper["source"])
        self.assertIn("console.log(train_laps(laps));", row["source"])
        self.run_sdk.assert_not_called()

    def test_rejects_extra_code_before_sdk(self):
        for body in ("", "return 0;\n}\nfunction other(): u32 {\n return 0;", "return 0;\n}\n{\n return 1;",
                     "test(x(2) === 5); return 1;", "while (true) { }\n return 0;",
                     "console.log(1);\n return 0;", "return other(1);", "return 0; // answer",
                     "return 0; /* answer */", "return 0; import code;", "return 0; interface A {}",
                     "children + capacity", "return " + "0" * 2048 + ";"):
            with self.subTest(body=body), self.assertRaises(ValueError):
                teacher.prepare(PENCILS["id"], proposal(PENCILS["id"], body)["source"])
        old = "fn train_pencils(children: u32, capacity: u32) -> u32 !pure {\n    children\n}"
        with self.assertRaises(ValueError):
            teacher.prepare(PENCILS["id"], old)
        self.run_sdk.assert_not_called()

    def test_rejects_forged_inputs_and_ids(self):
        for programs in ([], [dict(PENCILS, id="unknown")], [dict(PENCILS, cases=[])],
                         [dict(PENCILS, expected="1")], [PENCILS] * 9,
                         [dict(PENCILS, source="invalid"), PENCILS]):
            with self.subTest(programs=programs), self.assertRaises(ValueError):
                teacher.verify(self.sdk, {"programs": programs})
        for payload in ("", "not base64", base64.b64encode(b'{"programs":[],"programs":[]}').decode()):
            with self.subTest(payload=payload), self.assertRaises(ValueError):
                teacher.decode(payload)
        with self.assertRaises(ValueError):
            teacher.prepare(BUS["id"], PENCILS["source"])
        self.run_sdk.assert_not_called()

    def test_duplicate_lesson_id_prevents_output_even_after_verification(self):
        os.environ["BATCH"] = encoded({"programs": [PENCILS, proposal("train_pencils", "return children;")]})
        with self.assertRaises(ValueError):
            teacher.main()
        self.assertFalse(self.output.exists())

    def test_writer_rebuilds_expected_rows_without_running_code(self):
        row = self.row
        for items in ([], [PENCILS] * 2, [dict(PENCILS, cases=[])], [dict(PENCILS, task="other")],
                      [dict(PENCILS, id="train_bus")], [dict(PENCILS, source=row["source"])]):
            with self.subTest(items=items), self.assertRaises(ValueError):
                teacher.validate_verified(encoded({"verified": items}))
        args, want = row["cases"][0]
        for rows in ([], [row, row], [dict(row, id="train_bus")], [dict(row, task="other")],
                     [dict(row, cases=[[args, "999"], *row["cases"][1:]])],
                     [dict(row, cases=[[["99", "99"], want], *row["cases"][1:]])],
                     [dict(row, source=row["source"].replace("console.log(train_pencils(children, capacity));",
                                                             "console.log(999);"))]):
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                teacher.validate_verified(encoded(rows))
        self.run_sdk.assert_not_called()

    def test_existing_filename_or_same_shape_prevents_regeneration(self):
        self.generated.mkdir()
        for name, source in (("train_pencils", self.row["source"].replace("- 1", "+ 2")),
                             ("another", self.row["source"].replace("children", "people").replace("- 1", "- 2"))):
            path = self.generated / (name + ".json")
            path.write_text(json.dumps([dict(self.row, id=name, source=source)]))
            with self.subTest(name=name):
                self.assertEqual(teacher.verify(self.sdk, {"programs": [PENCILS]}), [])
                with self.assertRaises(ValueError):
                    teacher.validate_verified(encoded({"verified": [PENCILS]}))
            path.unlink()
        self.run_sdk.assert_not_called()

    def test_partial_batch_keeps_only_distinct_verified_rows(self):
        duplicate = proposal("train_shelf", "return donated === 0 ? 0 : (books + donated - 1) / donated;")
        invalid = proposal("train_laps", "console.log(laps); return 0;")
        self.run_sdk.side_effect = [reply(), reply(), reply(), reply(dict(PASS, ok=False), status=1)]
        batch = {"programs": [invalid, PENCILS, duplicate, BUS]}
        self.assertEqual(teacher.verify(self.sdk, batch), [self.row])
        self.assertEqual(self.run_sdk.call_count, 4)
        with self.assertRaises(ValueError):
            teacher.validate_verified(encoded({"verified": [PENCILS, duplicate]}))


if __name__ == "__main__":
    unittest.main()
