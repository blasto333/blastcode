"""Check the project scorer without compiling or executing a program."""
import json
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import scoring
import worker

COMMAND = ["mock-sandbox"]
HEADER = "function intermission(minutes: u32): string"
FIX = HEADER + ' {\n    return minutes >= 90 ? "With a break" : "No break";\n}'


def success(command, task, code, mode):
    outputs = [[0, answer + "\n"] for _, answer in task["cases"]]
    return dict(compiled=True, tests=True, params=True, names=True, passed=len(outputs),
                native_ms=1 if outputs else None, wasi_ms=3 if outputs else None,
                disagreement=False, native=outputs, wasi=outputs), None


class Scoring(unittest.TestCase):
    def setUp(self):
        mock = patch.object(scoring.replay, "run", side_effect=success)
        self.run = mock.start()
        self.addCleanup(mock.stop)

    def test_exact_read(self):
        answer = "intermission\nNight Bus (90 min)\nNo break"
        for suffix in ("", "\n"):
            score = scoring.score("small", "read", " main.blasto\n", answer + suffix, "stop", None)
            self.assertEqual(score, dict(located=True, compiled=None, correct=True, verify_ms=0,
                                         native_ms=None, wasi_ms=None))
        for wrong in (answer + "\n\n", answer + " ", " " + answer, answer.split("\n", 1)[1],
                      answer.replace("intermission", "main"), answer.replace("No break", "With a break")):
            self.assertFalse(scoring.score("small", "read", "main.blasto", wrong, "stop", None)["correct"])
        self.assertFalse(scoring.score("small", "read", "other.blasto", answer, "stop", None)["located"])
        self.assertFalse(scoring.score("small", "read", "main.blasto", answer, "length", None)["correct"])
        self.run.assert_not_called()

    def test_build_checks(self):
        answer = "```blasto\nfunction main(): void {}\n```"
        with patch.object(scoring.time, "monotonic_ns", side_effect=[1_000_000, 7_000_000]):
            result = scoring.score("small", "build", "", answer, "stop", COMMAND)
        self.assertEqual(result, dict(located=None, compiled=True, correct=True, verify_ms=6,
                                      native_ms=1, wasi_ms=3))
        self.assertIs(type(result["verify_ms"]), int)
        command, task, code, mode = self.run.call_args.args
        self.assertEqual((command, code, mode), (COMMAND, "function main(): void {}", "measure"))
        self.assertEqual(task["names"], ["town", "wind", "rain"])
        self.assertEqual(task["params"], ["string", "u32", "u32"])
        self.run.side_effect = None
        for field in ("compiled", "params", "names", "tests", "passed", "disagreement"):
            run, _ = success(command, task, code, mode)
            run[field] = 0 if field == "passed" else not run[field]
            self.run.return_value = run, None
            with self.subTest(field=field):
                result = scoring.score("small", "build", "", answer, "stop", COMMAND)
                self.assertFalse(result["correct"])
                self.assertEqual(result["compiled"], run["compiled"])

    def test_skip_without_verification(self):
        for skill, selection, text, reason in [
            ("build", "", "function main(): void {}", "length"),
            ("build", "", "é" * 4097, "stop"),
            ("repair", "main.blasto", FIX, "blocked"),
            ("repair", "../main.blasto", FIX, "stop"),
            ("repair", "main.blasto", FIX.replace("{\n", "{\n" + " " * 8000), "stop"),
        ]:
            result = scoring.score("small", skill, selection, text, reason, COMMAND)
            self.assertIsNone(result["compiled"])
            self.assertFalse(result["correct"])
            self.assertEqual(result["verify_ms"], 0)
            self.assertIsNone(result["native_ms"])
            self.assertIsNone(result["wasi_ms"])
        self.run.assert_not_called()

    def test_repair_changes_only_one_function(self):
        result = scoring.score("small", "repair", "main.blasto", FIX, "stop", COMMAND)
        self.assertTrue(result["located"] and result["correct"])
        original = (scoring.HERE / "fixtures/small/main.blasto").read_text()
        self.assertEqual(self.run.call_args.args[2], original.replace("minutes > 90", "minutes >= 90"))

    def test_simple_messages_allow_either_matching_quote(self):
        single = FIX.replace('"', "'")
        result = scoring.score("small", "repair", "main.blasto", single, "stop", COMMAND)
        self.assertTrue(result["correct"])
        original = (scoring.HERE / "fixtures/small/main.blasto").read_text()
        self.assertEqual(self.run.call_args.args[2], original.replace(FIX.replace(">=", ">"), single))
        self.run.reset_mock()
        for broken in (single.replace("'", '"', 1), single.replace("'", "", 1)):
            result = scoring.score("small", "repair", "main.blasto", broken, "stop", COMMAND)
            self.assertFalse(result["correct"])
        self.run.assert_not_called()

    def test_rejects_changes_outside_expression(self):
        for proposal in (FIX.replace("minutes", "n"), FIX.replace(": string", ""), FIX.replace("u32", "u16"),
                         FIX.replace("intermission", "other"), FIX + "\nfunction extra(): void {}",
                         FIX + '\ntest(intermission(0) === "No break");', "notes\n" + FIX,
                         FIX.replace("With a break", "{Hi}"), FIX.replace("return", "// comment\nreturn"),
                         FIX.replace("return", "/*comment*/ return"), FIX.replace("return", "let n = 1; return"),
                         FIX.replace("return", "} { return"), FIX[:-1], FIX + "}", "minutes >= 90",
                         FIX.replace("return", "return 0; return"), FIX.replace("return", ""),
                         FIX.replace(";", ""), FIX.replace("minutes >=", "minutes ="),
                         FIX.replace("minutes >=", "minutes++ >="), FIX.replace("minutes >=", "minutes == 0 || minutes >="),
                         FIX.replace("minutes >=", "hidden(minutes) >="), FIX.replace("minutes >=", "/* */minutes >="),
                         FIX.replace("minutes >=", "minutes //"), FIX.replace("minutes >=", "minutes;\n} test("),
                         "fn intermission(minutes: u32) -> str !pure { minutes }"):
            with self.subTest(proposal=proposal):
                result = scoring.score("small", "repair", "main.blasto", proposal, "stop", COMMAND)
                self.assertIsNone(result["compiled"])
                self.assertFalse(result["correct"])
        self.run.assert_not_called()

    def test_each_target_keeps_its_original_header_and_tests(self):
        for size in scoring.SIZES:
            task = scoring._task(size, "repair")
            original = (scoring.HERE / "fixtures" / size / task["entry"]).read_text()
            helper = scoring._helper(original, task)[0]
            self.assertEqual(helper.count(task["before"]), 1)
            fixed = helper.replace(task["before"], task["after"])
            with self.subTest(size=size):
                self.assertEqual(scoring._repair(original, task, fixed.replace(": ", ":", 1)),
                                 original.replace(helper, fixed))
                self.assertIsNone(scoring._repair(original, task, fixed.replace("return", "return true; return")))
                with self.assertRaises(ValueError):
                    scoring._helper(original + "\n" + helper, task)

    def test_controls_cover_all_programs(self):
        def simulate(command, task, code, mode):
            self.assertEqual((command, mode), (COMMAND, "measure"))
            run, _ = success(command, task, code, mode)
            if "before" in task and task["before"] in code:
                run["passed"] -= 1
            return run, None

        self.run.side_effect = simulate
        scoring.controls(COMMAND)
        counts = [len(call.args[1]["cases"]) for call in self.run.call_args_list]
        self.assertEqual(counts.count(0), 14)
        self.assertEqual(counts.count(1), 3)
        self.assertEqual(len(counts), 26)

    def test_seed_adds_fresh_cases_to_actual_scoring_and_controls(self):
        for size in scoring.SIZES:
            for skill in ("build", "repair"):
                base = scoring._task(size, skill)["cases"]
                cases = scoring._task(size, skill, 42)["cases"]
                self.assertEqual(cases[:len(base)], base)
                self.assertEqual(len(cases), len(base) + 8)
                self.assertEqual(len(cases), len({tuple(args) for args, _ in cases}))
        scoring.score("small", "repair", "main.blasto", FIX, "stop", COMMAND, seed=42)
        self.assertEqual(len(self.run.call_args.args[1]["cases"]), 22)

    def test_controls_need_a_failing_case(self):
        with self.assertRaisesRegex(ValueError, "before repair"):
            scoring.controls(COMMAND)

    def test_sandbox_failure_stops_scoring(self):
        self.run.side_effect = RuntimeError("sandbox unavailable")
        with self.assertRaisesRegex(RuntimeError, "sandbox unavailable"):
            scoring.score("small", "repair", "main.blasto", FIX, "stop", COMMAND)
        self.run.assert_called_once()


class Timing(unittest.TestCase):
    """Exercise the worker and replay together with no real file, clock or subprocess."""

    def setUp(self):
        self.elapsed = 0
        self.enterContext(patch.object(worker, "FILE"))
        clock = self.enterContext(patch.object(worker, "time"))
        clock.monotonic_ns.side_effect = lambda: self.elapsed
        self.compiler = self.enterContext(patch.object(worker, "compiler", side_effect=self.compile))
        self.enterContext(patch.object(worker, "inline_tests", side_effect=self.inline_tests))
        self.execute = self.enterContext(patch.object(worker, "execute", side_effect=self.launch))
        node = self.enterContext(patch.object(worker, "subprocess"))
        node.check_output.return_value = b"v22.0.0"
        self.enterContext(patch.object(scoring.replay.subprocess, "check_output", side_effect=self.sandbox))

    def sandbox(self, command, **kwargs):
        self.assertEqual(command, COMMAND)
        return json.dumps(worker.run(**json.loads(kwargs["input"]))).encode()

    def compile(self, *args):
        self.elapsed += 100_000_000
        return dict(ok=True, functions=[dict(name="main", signature="function main(n: u32): void")])

    def inline_tests(self):
        self.elapsed += 50_000_000
        return True

    def launch(self, program, args):
        self.elapsed += 1_200_000 if program == ["./program"] else 4_600_000
        return [0, args[0] + "\n"]

    def test_case_totals_without_retries_or_extra_checks(self):
        task = {"cases": [(["1"], "1"), (["2"], "2"), (["3"], "3")]}
        measured, edits = scoring.replay.run(COMMAND, task, "source", "measure")
        self.assertIsNone(edits)
        self.assertEqual(self.execute.call_count, 6)
        self.assertEqual(measured["passed"], 3)
        self.assertEqual((measured.pop("native_ms"), measured.pop("wasi_ms")), (4, 14))
        for mode in ("verify", "first"):
            self.assertEqual(scoring.replay.run(COMMAND, task, "source", mode), (measured, None))
        self.assertEqual(scoring.replay.run(COMMAND, task, "source", "suggest"), (None, None))
        self.assertEqual(self.execute.call_count, 18)

    def test_no_program_runs(self):
        control, _ = scoring.replay.run(COMMAND, {"cases": []}, "source", "measure")
        self.assertEqual((control["native_ms"], control["wasi_ms"]), (None, None))
        self.compiler.reset_mock()
        self.compiler.side_effect = None
        self.compiler.return_value = dict(ok=False, code="parse", edits=["suggestion"])
        score = scoring.score("small", "build", "", "invalid", "stop", COMMAND)
        self.compiler.assert_called_once_with("check")
        self.assertFalse(score["compiled"] or score["correct"])
        self.assertEqual((score["native_ms"], score["wasi_ms"]), (None, None))
        self.assertEqual(scoring.replay.run(COMMAND, {"cases": []}, "source", "verify"),
                         (scoring.replay.rejected("parse"), None))
        for mode in ("first", "suggest"):
            self.assertEqual(scoring.replay.run(COMMAND, {"cases": []}, "source", mode),
                             (scoring.replay.rejected("parse"), ["suggestion"]))
        self.execute.assert_not_called()


if __name__ == "__main__":
    unittest.main()
