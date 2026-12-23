"""Check guide comparisons against synthetic files and saved usage, entirely offline."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

import guide_size

BENCH = guide_size.BENCH
SCRIPT = Path(guide_size.__file__)
ARCHIVED_GUIDES = sorted((BENCH / "contexts").glob("*.txt"))


class Examples(unittest.TestCase):
    def test_only_programs_count(self):
        result = guide_size.examples('''Try `function main(): void` or a while loop.
Example:
```blasto
function main(): void {
    // if for "x".trim()
    console.log("while console.log( name.toUpperCase( //");
    console.log(`again if foo.trim()`);
}
```
```output
function main(): void { if }
```
```blasto
function helper(): void {}
```
```blasto
function main(): void {}''')
        self.assertEqual(result["examples"], 1)
        self.assertEqual(result["outputs"], 1)
        self.assertEqual(result["coverage"], {"text": 0, "multiple_prints": 1, "if": 0,
                                               "loop": 0, "helper": 0, "test": 0})

    def test_current_guides_are_the_default(self):
        report = {item["guide"]: item for item in guide_size.compare([])}
        self.assertEqual(report["cards.txt"]["examples"], 4)
        self.assertEqual(report["cards.txt"]["coverage"]["text"], 2)
        self.assertEqual(report["cards.txt"]["coverage"]["multiple_prints"], 1)
        self.assertEqual(report["short.txt"]["coverage"]["test"], 1)
        self.assertEqual(report["reading.txt"]["outputs"], 2)
        self.assertEqual(report["text.txt"]["coverage"]["text"], 6)
        self.assertNotIn("original.txt", report)
        for name, item in report.items():
            raw = (guide_size.GUIDES / name).read_bytes()
            self.assertEqual(item["sha256"], hashlib.sha256(raw).hexdigest())

    def test_archived_guide_formats(self):
        def metrics(name):
            return guide_size.examples((BENCH / "contexts" / name).read_text(encoding="utf-8"))

        reading = metrics("reading.txt")
        self.assertEqual((reading["examples"], reading["outputs"]), (2, 2))
        self.assertEqual(reading["coverage"]["text"], 1)
        self.assertEqual(metrics("original.txt")["examples"], 0)
        self.assertEqual(metrics("text-v2.txt")["examples"], 6)
        builtins = metrics("short-builtins.txt")
        self.assertEqual((builtins["examples"], builtins["library_snippets"]), (2, 22))
        short = metrics("short-v3.txt")
        self.assertEqual((short["examples"], short["outputs"]), (2, 1))
        self.assertEqual(short["coverage"], {"text": 0, "multiple_prints": 1, "if": 1,
                                             "loop": 1, "helper": 1, "test": 1})


class Archives(unittest.TestCase):
    def test_repository_rename_only_applies_to_archived_guides(self):
        saved = BENCH / "contexts/updated.txt"
        with tempfile.TemporaryDirectory() as tmp:
            draft = Path(tmp) / saved.name
            draft.write_bytes(saved.read_bytes())
            archived, candidate = guide_size.compare([saved, draft])
            self.assertTrue(archived["runs"])
            self.assertEqual(candidate["sha256"], hashlib.sha256(draft.read_bytes()).hexdigest())
            self.assertEqual(candidate["runs"], [])

    def test_discover_new_guides_and_matching_runs(self):
        with tempfile.TemporaryDirectory() as tmp:
            bench = Path(tmp)
            contexts = bench / "contexts"
            contexts.mkdir()
            program = b"""```blasto
function cart.total(price: u32): u32 { return price * 2; }
function main(): void { console.log(cart.total(4)); }
```
"""
            (contexts / "shop.txt").write_bytes(program)
            (contexts / "read.txt").write_bytes(b"Read the program.")
            row = {"context_sha256": hashlib.sha256(program).hexdigest(),
                   "prompt_tokens": 25, "total": 2}
            runs = {"write": row, "write-after": dict(row, prompt_tokens=0)}
            for name in ("first", "second"):
                archive = bench / f"{name}-results.json"
                archive.write_text(json.dumps({"model": name, "runs": runs}), encoding="utf-8")
            guides = {g["guide"]: g for g in guide_size.compare(sorted(contexts.glob('*.txt')), bench)}
            self.assertEqual(guides["read.txt"]["runs"], [])
            self.assertEqual(guides["shop.txt"]["coverage"]["helper"], 1)
            self.assertEqual([(r["model"], r["run"], r["prompt_tokens"])
                              for r in guides["shop.txt"]["runs"]],
                             [("first", "write", 25), ("second", "write", 25)])

    def test_exact_bytes_and_missing_usage(self):
        with tempfile.TemporaryDirectory() as tmp:
            bench = Path(tmp)
            path = bench / "cards.txt"
            raw = "café\r\n\r\nend".encode()
            path.write_bytes(raw)
            digest = hashlib.sha256(raw).hexdigest()
            row = {"context_sha256": digest, "completion_tokens": 99}
            runs = {"missing": row, "wrong": {"context_sha256": "other", "prompt_tokens": 88}}
            for value in [True, -1, 3.5, "42", None, 0]:
                runs[str(value)] = dict(row, prompt_tokens=value)
            archive = bench / "sample-results.json"
            archive.write_text(json.dumps({"model": "test", "runs": runs}), encoding="utf-8")
            guide, = guide_size.compare([path], bench)
            self.assertEqual((guide["bytes"], guide["lines"]), (len(raw), 3))
            self.assertEqual([run["prompt_tokens"] for run in guide["runs"]], [0])
            archive.write_text(json.dumps({"runs": runs}), encoding="utf-8")
            self.assertEqual(guide_size.compare([path], bench)[0]["runs"], [])

    def test_saved_usage(self):
        # Independently sum the recorded first replies, excluding compiler replays.
        guides = guide_size.compare(ARCHIVED_GUIDES)
        actual = {(r["archive"], r["run"], r["model"], guide["sha256"]): r["prompt_tokens"]
                  for guide in guides for r in guide["runs"]}
        for path in BENCH.glob("*-records.jsonl"):
            archive = path.name.replace("-records.jsonl", "-results.json")
            expected = Counter()
            for line in path.read_bytes().splitlines():
                item = json.loads(line)
                reply = item["reply"]
                key = (archive, item["run"], reply["model"], reply["context_sha256"])
                expected[key] += reply["usage"]["prompt_tokens"]
            self.assertEqual({k: n for k, n in actual.items() if k[0] == archive}, dict(expected))

    def test_older_summaries(self):
        counts = {(g["guide"], r["archive"], r["run"]): r["prompt_tokens"]
                  for g in guide_size.compare(ARCHIVED_GUIDES) for r in g["runs"]}
        self.assertEqual(counts["updated.txt", "results.json", "holdout/updated"], 18246)
        self.assertEqual(counts["short.txt", "compiler-trial.json", "short"], 21648)
        self.assertEqual(counts["reading.txt", "compiler-trial.json", "reading_input_placement/before"], 11130)
        self.assertEqual(counts["short-v2.txt", "text-trial.json", "short-v2.txt"], 10603)
        self.assertEqual(counts["text.txt", "text-adapter.json", "transfer/lora"], 7545)
        self.assertEqual(counts["print-public.txt", "print-results.json", "public-before"], 60447)
        self.assertNotIn(("print-public.txt", "print-results.json", "public-after"), counts)
        self.assertNotIn(("text-v2.txt", "spacing-results.json", "literal-preview"), counts)


class Command(unittest.TestCase):
    def test_candidate_and_saved_guide(self):
        with tempfile.TemporaryDirectory() as tmp:
            saved = BENCH / "contexts/cards.txt"
            candidate = Path(tmp) / "cards.txt"
            candidate.write_bytes(saved.read_bytes() + b"\n")
            cmd = [sys.executable, "-I", SCRIPT, candidate.name, saved]
            original, changed = json.loads(subprocess.check_output([*cmd, "--json"], cwd=tmp))
            self.assertEqual((original["guide"], original["examples"]), (str(saved), 4))
            self.assertEqual(changed["guide"], candidate.name)
            self.assertEqual(changed["runs"], [])
            self.assertEqual(changed["lines"], original["lines"] + 1)
            output = subprocess.check_output(cmd, cwd=tmp, text=True)
            self.assertIn("unavailable", output)
            self.assertRegex(output, r"13713\s+32\s+qwen2.5-coder-1.5b-instruct\s+cards-results.json\s+write-cards")


if __name__ == "__main__":
    unittest.main()
