"""Offline tests for the training-only chat exporter."""
from collections import Counter
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import practice


def pairs(path):
    return [json.loads(line)["messages"] for line in path.read_bytes().splitlines()]


class Practice(unittest.TestCase):
    def setUp(self):
        folder = TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name).resolve()
        self.out = self.root / "practice.jsonl"

    def test_real_pool_cli_and_disjoint_sizes(self):
        rows = [record["row"] for record in practice.export_pool.records()]
        for skill in ("read", "write"):
            selected = [row for row in rows if row["kind"] == skill]
            if skill == "read":
                expected = [answer for row in selected for _, answer in row["cases"]]
            else:
                expected = [row["source"] for row in selected]
            out = self.root / f"{skill}.jsonl"
            result = subprocess.run([sys.executable, "-IBS", HERE / "practice.py",
                                     "--skill", skill, "--out", out], capture_output=True, timeout=20)
            self.assertEqual(result.returncode, 0, result.stderr)
            summary = f"{len(expected)} {skill} examples from {len(selected)} programs"
            self.assertIn(summary, result.stdout.decode())
            self.assertEqual([pair[1]["content"] for pair in pairs(out)], expected)

            grouped = Counter()
            programs = 0
            for size in ("short", "medium", "long"):
                part = self.root / f"{skill}-{size}.jsonl"
                count, examples = practice.export(part, skill, size)
                programs += count
                lines = part.read_bytes().splitlines()
                self.assertEqual(examples, len(lines))
                self.assertTrue(grouped.keys().isdisjoint(lines))
                grouped.update(lines)
            self.assertEqual(programs, len(selected))
            self.assertEqual(grouped, Counter(out.read_bytes().splitlines()))

    def test_read_all_includes_the_large_writing_programs(self):
        with self.assertRaises(ValueError):
            practice.export(self.out, "write", all_reading=True)
        rows = [entry["row"] for entry in practice.export_pool.records()]
        self.assertEqual(practice.export(self.out, "read", all_reading=True),
                         (len(rows), sum(len(r["cases"]) for r in rows)))
        out = self.root / "long.jsonl"
        self.assertEqual(practice.export(out, "read", "long", all_reading=True), (4, 39))
        messages = pairs(out)
        self.assertIn("function main(", messages[0][0]["content"])
        self.assertNotIn("Assign cabins to groups", messages[0][0]["content"])
        self.assertIn("Guests 15", messages[0][1]["content"])

    def test_reading_prompts_omit_assertions_but_writing_keeps_them(self):
        row = next(item["row"] for item in practice.export_pool.records() if item["row"]["id"] == "rooms")
        text = row["source"]
        self.assertIn('"West/A2"', text)
        self.assertEqual(next(practice.examples(row))[1], text)
        for prompt, answer in practice.examples(dict(row, kind="read")):
            self.assertNotIn("test(", prompt)
            self.assertNotIn('"West/A2"', prompt)
            self.assertIn("function location(", prompt)
        self.assertEqual(row["source"], text)
        literal = 'function main(): void { console.log("test(1);"); }'
        self.assertEqual(practice.reading_source(literal), literal)
        with self.assertRaises(ValueError):
            practice.reading_source("test(\nfoo() === 0);")

    def test_named_inputs_and_exact_answers(self):
        source = "function main(label: string, show: boolean, n: i8, k: u64): void {\n    console.log(label);\n}\n"
        label = 'Café "line"\n  '
        row = dict(id="text", kind="read", source=source, task="", cases=[
            [[label, "false", "-128", "18446744073709551615"], "  hidden\n\nanswer \r\n"],
            [["true", "true", "127", "0"], ""]])
        with patch.object(practice.export_pool, "records", return_value=[{"row": row}]):
            self.assertEqual(practice.export(self.out, "read"), (1, 2))
        first, second = pairs(self.out)
        self.assertEqual(first, [
            {"role": "user", "content": source + 'label = "Café \\"line\\"\\n  "\nshow = false\n'
             'n = -128\nk = 18446744073709551615\nOutput:'},
            {"role": "assistant", "content": "  hidden\n\nanswer \r\n"}])
        self.assertEqual(second[0]["content"], source + 'label = "true"\nshow = true\nn = 127\nk = 0\nOutput:')
        self.assertEqual(second[1]["content"], "")

    def test_one_complete_writing_answer_without_cases(self):
        source = 'function main(s: string): void {\n' + '    console.log(s);\n' * 100 + '}\n\n'
        row = dict(id="long", kind="write", source=source, task="Repeat the input.",
                   cases=[[["secret A"], "hidden A"], [["secret B"], "hidden B"]])
        with patch.object(practice.export_pool, "records", return_value=[{"row": row}]):
            self.assertEqual(practice.export(self.out, "write", "long"), (1, 1))
        self.assertEqual(pairs(self.out), [[
            {"role": "user", "content": practice.INSTRUCTION + row["task"]},
            {"role": "assistant", "content": source}]])

    def test_size_boundaries_ignore_blank_lines(self):
        for size, lengths in (("short", (1, 12)), ("medium", (13, 49)), ("long", (50, 100))):
            for length in lengths:
                self.assertEqual(practice.program_size("console.log(1);\n \t\n\n" * length), size)

    def test_bad_bindings_leave_no_file(self):
        good = dict(id="one", kind="read", source="function main(): void { console.log(1); }", task="", cases=[[[], "1"]])
        self.assertEqual(list(practice.examples(good)), [(good["source"] + "\n\nOutput:", "1")])
        for fields, args in (("x: str", ["a"]), ("x: bool", ["true"]),
                             ("x: string", []), ("", ["unexpected"]), ("x: string @stdin", ["a"]),
                             ("x: u8, x: string", ["1", "b"]), ("x: boolean", ["True"]),
                             ("x: u8", ["-1"]), ("x: u8", ["256"]), ("x: i8", ["-129"]),
                             ("x: i64", ["3\nOutput:"]), ("x: unknown", ["value"])):
            bad = dict(good, id="bad", source=f"function main({fields}): void {{ console.log(2); }}", cases=[[args, "2"]])
            with self.subTest(fields=fields, args=args), patch.object(
                    practice.export_pool, "records", return_value=[{"row": good}, {"row": bad}]):
                with self.assertRaisesRegex(ValueError, "bad"):
                    practice.export(self.out, "read")
                self.assertFalse(self.out.exists())

    def test_output_must_be_fresh_and_unlinked(self):
        self.out.write_bytes(b"existing")
        with patch.object(practice.export_pool, "records", return_value=[]):
            with self.assertRaises(FileExistsError):
                practice.export(self.out, "write")
            self.assertEqual(self.out.read_bytes(), b"existing")
            link = self.root / "alias"
            try:
                link.symlink_to(self.root, target_is_directory=True)
            except OSError as error:
                self.skipTest(f"Cannot create symlinks: {error}")
            with self.assertRaises(ValueError):
                practice.export(link / "new.jsonl", "read")
            self.assertFalse((self.root / "new.jsonl").exists())


if __name__ == "__main__":
    unittest.main()
