"""Offline checks of the owner-reviewed score inputs. Uses dummy text only."""
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import validate_pair
from validate_pair import bench, paired


class ReviewedAnswers(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.src = self.root / "score-source"
        self.dst = self.root / "review-input"
        self.folder = self.src / "comparison"
        self.folder.mkdir(parents=True)
        for name in ("reader.gguf", "training.log", "versions.txt", "comparison/summary.json"):
            (self.src / name).write_text("unused")
        self.digests = {}
        for variant in ("base", "adapter"):
            reply = dict(text=variant, finish="stop", prompt_tokens=17, completion_tokens=1)
            with patch.object(bench.infer, "ask", return_value=reply):
                data = bench.collect(paired.CONFIG, "qwen05", "qwen05", None, already_running=True)
            self.save(variant, bench.encode(data))

    def save(self, variant, raw):
        (self.folder / (variant + ".json")).write_bytes(raw)
        self.digests[variant] = bench.infer.digest(raw)
        (self.src / "SHA256SUMS").write_text("".join(
            f"{digest}  comparison/{name}.json\n" for name, digest in self.digests.items()))

    def stage(self, variant="base", model="qwen05", reviewed=None):
        validate_pair.stage(self.src, self.dst, variant, model, reviewed or self.digests["base"], "1123")

    def test_only_the_selected_file_is_staged(self):
        for variant in ("base", "adapter"):
            self.dst = self.root / variant
            self.stage(variant, reviewed=self.digests[variant])
            self.assertEqual({p.name for p in self.dst.iterdir()}, {"source.json", "answers.json"})
            self.assertEqual((self.dst / "answers.json").read_bytes(),
                             (self.folder / (variant + ".json")).read_bytes())
            self.assertEqual(json.loads((self.dst / "source.json").read_bytes())["source"], variant)
            with self.assertRaises(FileExistsError):
                self.stage(variant, reviewed=self.digests[variant])

    def test_normal_benchmark(self):
        folder = self.root / "normal"
        folder.mkdir()
        raw = (self.folder / "base.json").read_bytes()
        (folder / "answers.json").write_bytes(raw)
        (folder / "summary.json").write_bytes(b"{}")
        self.src = folder
        self.stage("benchmark")
        self.assertEqual((self.dst / "answers.json").read_bytes(), raw)

    def test_wrong_selection_or_digest(self):
        for source, label in (("benchmark", "qwen05"), ("base", "qwen15"), ("../base", "qwen05"),
                              ("adapter", "qwen05")):
            with self.subTest(source=source, label=label), self.assertRaises(ValueError):
                self.stage(source, label)
        (self.folder / "base.json").write_bytes((self.folder / "adapter.json").read_bytes())
        with self.assertRaises(ValueError):
            self.stage()
        self.assertFalse(self.dst.exists())

    def test_changed_metadata_even_with_reviewed_hash(self):
        data = json.loads((self.folder / "base.json").read_bytes())
        self.save("base", bench.encode(dict(data, config=dict(data["config"], guide="public"))))
        with self.assertRaises(ValueError):
            self.stage()
        data["rows"][0]["request"] = "0" * 64
        self.save("base", bench.encode(data))
        with self.assertRaises(ValueError):
            self.stage()
        self.assertFalse(self.dst.exists())

    def test_duplicate_path_or_link(self):
        extra = self.src / "answers.json"
        extra.write_text("another file")
        with self.assertRaises(ValueError):
            self.stage()
        extra.unlink()
        path = self.folder / "base.json"
        extra = self.root / "copy"
        path.rename(extra)
        path.symlink_to(extra)
        with self.assertRaises(ValueError):
            self.stage()
        path.unlink()
        path.hardlink_to(extra)
        with self.assertRaises(ValueError):
            self.stage()
        extra.unlink()
        other = self.root / "outside"
        self.folder.rename(other)
        self.folder.symlink_to(other, target_is_directory=True)
        with self.assertRaises(ValueError):
            self.stage()
        self.assertFalse(self.dst.exists())


if __name__ == "__main__":
    unittest.main()
