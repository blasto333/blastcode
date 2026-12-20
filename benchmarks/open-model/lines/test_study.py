"""Offline audits. No downloads, model calls or execution of replies."""
from collections import Counter
from copy import deepcopy
import json
import os
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import archive
import compare_scores
import fit
import index
import paired
import results
import study
import writing
from paired import bench
from results import report
from study import load


class Study(unittest.TestCase):
    def test_saved_trials(self):
        self.assertEqual(archive.reading(), load("evidence/results.json"))

    def test_old_answers_are_excluded_from_current_trials(self):
        evidence = HERE / "evidence"
        with self.assertRaisesRegex(ValueError, "mismatched request"):
            results.scores("qwen05", report.load(evidence / "qwen05.jsonl"))
        for name in ("writing/answers", "comparison/base", "comparison/adapter"):
            with self.assertRaisesRegex(ValueError, "changed request"):
                bench.validated(load(f"evidence/{name}.json"))
        with self.assertRaisesRegex(ValueError, "changed request"):
            compare_scores.compare(evidence / "comparison", evidence / "base-scores", evidence / "adapter-scores")

    def test_reviewed_writing(self):
        report = writing.rebuild(HERE / "evidence/writing")
        self.assertEqual(report, load("evidence/writing/results.json"))
        self.assertEqual(report["0"]["header"]["after"]["vs_compact"],
                         {"gained": ["score-slip"], "lost": ["lift-status"]})

    def test_reviewed_adapter_scores(self):
        evidence = HERE / "evidence"
        for suffix in ("", "42"):
            actual = archive.paired(suffix or "0")
            self.assertEqual(actual, load(f"evidence/paired{suffix}.json"))
            self.assertEqual(actual["seed"], suffix or "0")
        log = (evidence / "training.txt").read_text()
        self.assertIn(archive.TRAINING, log)
        self.assertNotEqual(fit.DATA, archive.TRAINING)
        self.assertIn(actual["adapter_sha256"] + "  reader.gguf", log)

    def test_reference_answers(self):
        read, write = load("read.json"), load("write.json")
        self.assertEqual((len(read), len(write)), (24, 12))
        self.assertEqual(Counter(r.get("requires") for r in write), {None: 8, "helper": 2, "loop": 2})
        self.assertEqual(len({r["id"] for r in read + write}), 36)
        verified = report.load(HERE / "controls.jsonl")
        originals = report.load(archive.FIXTURES / "controls.jsonl")
        old = archive.fixture("read.json") + archive.fixture("write.json")
        for current, prior, control, earlier in zip(read + write, old, verified, originals, strict=True):
            self.assertIn("function main(", current["source"])
            self.assertEqual(earlier["source"], study.infer.digest(prior["source"].encode()))
            self.assertEqual(control, dict(earlier, source=control["source"]))
            for field in ("id", "args", "expected", "names", "cases", "requires"):
                self.assertEqual(current.get(field), prior.get(field))
        for row, item in zip(read + write, verified, strict=True):
            self.assertRegex(row["id"], r"^[a-z][a-z0-9-]{1,50}$")
            self.assertEqual(item["id"], row["id"])
            self.assertEqual(item["source"], study.infer.digest(row["source"].encode()))
            expected = [v for _, v in row["cases"]] if "cases" in row else [row["expected"]]
            self.assertIn(len(expected), (1, 5))
            self.assertTrue(all("\n" in s for s in expected))
            for target in ("native", "wasi"):
                self.assertEqual(item[target], [[0, v + "\n"] for v in expected])

    def test_separation(self):
        rows = load("read.json") + load("write.json")
        pattern = fit.export_pool.diversity.shape
        test_patterns = {pattern(row["source"]) for row in rows}
        self.assertEqual(len(test_patterns), len(rows))
        for entry in fit.export_pool.records():
            self.assertNotIn(pattern(entry["row"]["source"]), test_patterns,
                             "Keep new training batches separate from the evaluation set")

    def test_request_freeze_and_leakage(self):
        bench.verify_inputs()
        self.assertEqual(study.frozen(), load("design.json"))
        self.assertEqual(paired.fingerprint(), load("pair-design.json"))
        for row in load("read.json"):
            changed = dict(row, expected="SECRET")
            for arm in study.ARMS:
                old = study.request("qwen05", row, arm)
                self.assertEqual(old, study.request("qwen05", changed, arm))
                self.assertEqual(len(old["messages"]), 2)
                if arm in study.FIND:
                    self.assertNotIn(row["source"], old["messages"][1]["content"])
                else:
                    self.assertIn(row["source"], old["messages"][1]["content"])
            public = study.request("qwen05", row, "public")
            self.assertEqual(public["messages"][0]["content"], (bench.INPUTS / "llms.txt").read_text())
            named = study.request("qwen05", row, "named")
            self.assertEqual(named["messages"][0]["content"], (bench.INPUTS / "focus.txt").read_text())
            named["messages"][0]["content"] += study.DEMO
            self.assertEqual(named, study.request("qwen05", row, "demo"))

    def test_worked_example_matches_the_guide(self):
        source = study.DEMO.split("Example:\n")[1].split("name =")[0]
        self.assertIn("function main(", source)
        self.assertEqual(source.count("console.log("), 2)
        self.assertIn(source, (HERE / "README.md").read_text())

    def test_selection_is_balanced(self):
        rows = load("read.json")
        self.assertEqual(set(load("find.json")), {row["id"] for row in rows})
        counts = Counter()
        for row in rows:
            menu = study.options(row)
            self.assertEqual(len(set(menu)), 4)
            counts[menu.index(row["id"] + ".blasto")] += 1
            for arm in ("map", "files"):
                body = study.request("qwen05", row, arm + "-list")
                literals = body.pop("grammar").removeprefix("root ::= ").split(" | ")
                self.assertEqual([json.loads(v) for v in literals], menu)
                self.assertEqual(body, study.request("qwen05", row, arm))
        self.assertEqual(counts, {i: 6 for i in range(4)})

    def test_reading_and_selection_are_strict(self):
        task = load("read.json")[0]
        def status(text, arm="named", finish="stop"):
            return results.status(dict(text=text, arm=arm, finish=finish), task)
        self.assertEqual(status(task["expected"] + "\n"), (True, True))
        self.assertEqual(status(task["expected"] + " "), (True, False))
        self.assertEqual(status(task["expected"].splitlines()[0]), (False, False))
        self.assertEqual(status(task["expected"], finish="length"), (False, False))
        self.assertEqual(status("locker-note.blasto", "files"), (True, True))
        self.assertEqual(status("Try locker-note.blasto", "files"), (False, False))
        self.assertEqual(status("../locker-note.blasto", "files"), (False, False))
        with self.assertRaises(ValueError):
            index.build(Path("missing"), [dict(task, id="../escape")])

    @unittest.skipUnless(os.environ.get("BLASTO"), "Pass BLASTO to rebuild the map")
    def test_map(self):
        self.assertEqual(index.build(Path(os.environ["BLASTO"]), load("read.json")), load("signatures.json"))

    def test_audit_rejects_bad_evidence(self):
        rows = [dict(**row, text="", finish="stop", ms=1, prompt_tokens=12, completion_tokens=0)
                for row, _ in study.requests("qwen05", study.ARMS)]
        self.assertEqual(results.scores("qwen05", rows)["map"]["correct"], 0)
        for invalid in (rows[1:], rows + [rows[0]], [dict(rows[0], ms=-1)] + rows[1:],
                        [dict(rows[0], request="bad")] + rows[1:]):
            with self.assertRaises(ValueError):
                results.scores("qwen05", invalid)

    def test_adapter_must_use_identical_requests(self):
        response = dict(text="", finish="stop", prompt_tokens=22, completion_tokens=1)
        with patch.object(bench.infer, "ask", return_value=response):
            data = bench.collect(paired.CONFIG, "qwen05", "qwen05", None, already_running=True)
        other = deepcopy(data)
        data["rows"][0]["text"] = load("read.json")[0]["expected"]
        other["rows"][1]["text"] = load("read.json")[1]["expected"]
        summary = paired.head_to_head(data, other)
        self.assertEqual(summary["read-public"]["gained"], 1)
        self.assertEqual(summary["read-public"]["lost"], 1)
        self.assertEqual(summary["write-compact"]["questions"], 12)
        self.assertNotIn("gained", summary["write-compact"])
        other["rows"][30]["request"] = "wrong"
        with self.assertRaises(ValueError):
            paired.head_to_head(data, other)
