"""Synthetic offline evidence. No model, compiler, or generated program runs here."""
from copy import deepcopy
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import compare_scores as scores
from compare_scores import paired, bench
from validate_pair import bind


def write(path, value):
    raw = bench.encode(value)
    path.write_bytes(raw)
    return bench.infer.digest(raw)


class CompareScores(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        self.comparison, self.base, self.adapter = [root / n for n in ("comparison", "base", "adapter")]
        self.comparison.mkdir()
        self.original = self.fixture(self.base)
        self.adapted = self.fixture(self.adapter)
        self.summary = dict(adapter_sha256="b" * 64,
                            comparisons=paired.head_to_head(self.original, self.adapted))
        write(self.comparison / "summary.json", self.summary)

    def fixture(self, folder, seed="0"):
        folder.mkdir()
        adapter = folder == self.adapter
        reply = dict(text=folder.name, finish="stop", prompt_tokens=18, completion_tokens=2 + int(adapter))
        with patch.object(bench.infer, "ask", return_value=reply):
            data = bench.collect(paired.CONFIG, paired.MODEL, paired.MODEL, None, already_running=True)
        raw = write(self.comparison / (folder.name + ".json"), data)
        pairs = bench.scoring_inputs(bench.validated(data), "lines", seed)
        runs, edits = [], []
        for row, task in pairs:
            if row["skill"] != "write":
                continue
            identity = {k: row[k] for k in scores.IDENTITY}
            outputs = [[0, want + "\n"] for _, want in task["cases"]]
            passed = dict(compiled=True, params=True, names=True, tests=True, passed=5,
                          disagreement=False, error=None, native=outputs, wasi=outputs)
            # Swap one success and one failure, then recover an extra answer with a compiler edit.
            i = len(runs)
            first = dict(passed, params=False) if i == int(adapter) else passed
            after = None
            if i == 2:
                first = bench.replay.rejected("parse")
                if adapter:
                    after = passed
                    edits.append(dict(**identity, code="a suggested copy"))
            runs.append(dict(**identity, first=first, after=after))
        write(folder / "observations.json", runs)
        approved = write(folder / "suggestions.json", edits) if edits else ""
        bind(dict(source=folder.name, model=paired.MODEL, run_id="123", reviewed=raw), folder, approved)
        write(folder / "summary.json", dict(summary=bench.metrics.summarize([r for r, _ in pairs], runs),
              config=paired.CONFIG, label=paired.MODEL, model_id=paired.MODEL, commit="a" * 40,
              **({"seed": seed} if seed != "0" else {})))
        return data

    def compare(self):
        return scores.compare(self.comparison, self.base, self.adapter)

    def test_paired_gains_losses_and_tokens(self):
        data = self.compare()
        public = data["writing"]["public"]
        self.assertEqual(public["first"], dict(base=10, adapter=10, gained=1, lost=1))
        self.assertEqual(public["after"], dict(base=10, adapter=11, gained=2, lost=1))
        self.assertEqual(public["adapter"]["fixed"], 1)
        self.assertEqual(public["adapter"]["first"]["types"], 10)
        self.assertEqual(public["adapter"]["first"]["behavior"], 11)
        self.assertEqual(public["base"]["completion_tokens"], 24)
        self.assertEqual(public["adapter"]["completion_tokens"], 36)
        self.assertEqual(data["writing"]["compact"]["after"]["gained"], 0)
        self.assertEqual(data["reading"]["public"]["questions"], 24)
        self.assertIn("loops", data["note"])

    def test_local_cli_without_github_summaries(self):
        for folder in (self.base, self.adapter):
            (folder / "summary.json").unlink()
        raw = subprocess.check_output([sys.executable, "-IB", scores.__file__,
                                       self.comparison, self.base, self.adapter])
        self.assertEqual(json.loads(raw), self.compare())
        self.assertNotIn(b"a suggested copy", raw)

    def test_generated_inputs_require_the_same_seed(self):
        self.adapter = self.base.parent / "new" / "adapter"
        self.adapter.parent.mkdir()
        self.fixture(self.adapter, "42")
        with self.assertRaisesRegex(ValueError, "seeds"):
            self.compare()
        self.base = self.adapter.parent / "base"
        self.fixture(self.base, "42")
        self.assertEqual(self.compare()["seed"], "42")
        # The same observations cannot be counted as passes for different inputs.
        path = self.adapter / "summary.json"
        write(path, dict(scores.load(path), seed="17"))
        with self.assertRaises(ValueError):
            self.compare()

    def test_matching_source_and_review_required(self):
        with self.assertRaises(ValueError):
            scores.compare(self.comparison, self.adapter, self.base)
        meta = scores.load(self.adapter / "source.json")
        for change in (dict(run_id="124"), dict(edits=""), dict(observations=None), dict(reviewed=None),
                       dict(reviewed="1" * 64), dict(edits="a" * 64), dict(observations="e" * 64),
                       dict(source="base"), dict(model="qwen15")):
            write(self.adapter / "source.json", dict(meta, **change))
            with self.subTest(change=change), self.assertRaises(ValueError):
                self.compare()

    def test_recompute_observations(self):
        for folder in (self.adapter, self.base):
            (folder / "summary.json").unlink()
        path = self.adapter / "observations.json"
        runs = scores.load(path)
        for invalid in (runs[:-1], runs + [runs[0]], runs[::-1],
                        [dict(runs[0], repeat=True), *runs[1:]]):
            self.reject_observations(invalid)
        bad = deepcopy(runs)
        bad[0]["first"]["wasi"][0] = [0, "wrong"]
        self.reject_observations(bad)
        bad = deepcopy(runs)
        bad[2]["after"] = None
        self.reject_observations(bad)
        bad = deepcopy(runs)
        bad[2]["after"]["passed"] = False
        self.reject_observations(bad)

    def test_rejected_size_and_unfinished_never_gain_credit(self):
        task = bench.tasks("lines", "write")[0]
        row = dict(model=paired.MODEL, arm="public", repeat=1, skill="write", id=task["id"])
        run = dict(model=paired.MODEL, arm="public", repeat=1, id=task["id"], after=None)
        for finish, text, reason in (("stop", "x" * 8193, "size"), ("length", "x", "unfinished")):
            pairs = [(dict(row, finish=finish, text=text), task)]
            result = scores.check_attempts(pairs, [dict(run, first=bench.replay.rejected(reason))], [])
            self.assertEqual(result["public"][task["id"]], (False, False))
            with self.assertRaises(ValueError):
                scores.check_attempts(pairs, [dict(run, first=bench.replay.rejected("parse"))], [])

    def reject_observations(self, rows):
        digest = write(self.adapter / "observations.json", rows)
        source = self.adapter / "source.json"
        write(source, dict(scores.load(source), observations=digest))
        with self.assertRaises(ValueError):
            self.compare()

    def test_recompute_summaries_and_compare_commits(self):
        path = self.base / "summary.json"
        original = scores.load(path)
        for change in (dict(commit="e" * 40), dict(summary={})):
            write(path, dict(original, **change))
            with self.assertRaises(ValueError):
                self.compare()
        write(path, original)
        self.summary["comparisons"]["read-public"]["gained"] = False
        write(self.comparison / "summary.json", self.summary)
        with self.assertRaises(ValueError):
            self.compare()

    def test_changed_request_after_review(self):
        self.adapted["rows"][-1]["request"] = "0" * 64
        digest = write(self.comparison / "adapter.json", self.adapted)
        path = self.adapter / "source.json"
        write(path, dict(scores.load(path), reviewed=digest))
        with self.assertRaises(ValueError):
            self.compare()


if __name__ == "__main__":
    unittest.main()
