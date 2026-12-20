"""Exercise the training archive using only the training folders and local fixtures."""
from collections import Counter
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import export_pool as pool


def example(key):
    return {"id": key, "task": "", "source": f'function main(): void {{ console.log("{key}"); }}\n',
            "cases": [[[], key]]}


class Export(unittest.TestCase):
    def setUp(self):
        folder = TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name).resolve()
        self.out = self.root / "pool.jsonl"
        self.generated = self.root / "training-v2/generated"

    def fixture(self):
        for n, (_, path) in enumerate(pool.inputs(self.root)):
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(json.dumps([example(str(n))]), encoding="utf-8")
        self.generated.mkdir()

    def test_real_pool_cli_preserves_rows_and_never_overwrites(self):
        command = [sys.executable, "-I", "-B", HERE / "export_pool.py", "--out", self.out]
        result = subprocess.run(command, capture_output=True, timeout=20)
        self.assertEqual(result.returncode, 0, result.stderr)
        data = self.out.read_bytes()
        self.assertTrue(data.endswith(b"\n"))
        records = [json.loads(line) for line in data.split(b"\n")[:-1]]
        counts = Counter(r["origin"] for r in records)
        self.assertEqual((counts["pilot"], counts["extra_v2"], counts["mixed"]), (400, 96, 12))
        self.assertEqual(counts["projects"], 44)
        self.assertEqual(counts["composed"], 320)
        for origin, total in (("projects", 291), ("composed", 4800)):
            additions = [r["row"] for r in records if r["origin"] == origin]
            self.assertEqual(sum(len(r["cases"]) for r in additions), total)
            for row in additions:
                self.assertEqual(row["kind"], "write")
                self.assertRegex(row["source"], r"(?m)^function main\([^()]*\): void \{")
                self.assertNotRegex(row["source"], r"\bfn |!pure|\blet mut |\bprint\(")
        self.assertEqual(len({r["row"]["id"] for r in records}), len(records))
        self.assertEqual(len({r["row"]["source"].strip() for r in records}), len(records))
        expected = []
        for origin, path in pool.inputs(pool.diversity.ROOT):
            name = path.relative_to(pool.diversity.ROOT).as_posix()
            for row in json.loads(path.read_bytes()):
                row.setdefault("kind", "write" if row["task"].strip() else "read")
                expected.append(dict(file=name, origin=origin, row=row))
        self.assertEqual(records, expected)
        self.out.write_bytes(b"keep me")
        self.assertNotEqual(subprocess.run(command, capture_output=True, timeout=20).returncode, 0)
        self.assertEqual(self.out.read_bytes(), b"keep me")

    def test_only_selected_inputs_and_sorted_generated_files(self):
        self.fixture()
        (self.root / "unrelated.json").write_text("invalid")
        (self.generated / "notes.txt").write_text("invalid")
        row = dict(example("z"), task="Print the label.", source='function main(): void { console.log("café"); }\n',
                   cases=[[[], "café"]])
        (self.generated / "z.json").write_text(json.dumps([row]))
        (self.generated / "a.json").write_text(json.dumps([example("a")]))
        pool.export(self.out, self.root)
        lines = [json.loads(line) for line in self.out.read_bytes().splitlines()]
        self.assertEqual(len(lines), 18)
        self.assertEqual(lines[-2]["row"], dict(example("a"), kind="read"))
        self.assertEqual(lines[-1], dict(file="training-v2/generated/z.json", origin="generated",
                                        row=dict(row, kind="write")))

    def test_invalid_or_duplicate_rows_leave_no_archive(self):
        self.fixture()
        row = example("new")
        bad = [[], {}, [None], [dict(row, id="0")], [dict(row, source="  " + example("0")["source"])],
               [row, row], [dict(row, kind="write")], [dict(row, cases=[])],
               [dict(row, cases=[[[1], "2"]])], [dict(row, cases=row["cases"] * 2)]]
        for encoded in ["{", '[{"id":"x","id":"y"}]', *map(json.dumps, bad)]:
            (self.generated / "bad.json").write_text(encoded)
            with self.subTest(encoded=encoded), self.assertRaises(ValueError):
                pool.export(self.out, self.root)
            self.assertFalse(self.out.exists())

    def test_reject_linked_inputs_and_output(self):
        self.fixture()
        outside = self.root / "other"
        outside.mkdir()
        try:
            self.out.symlink_to(outside / "absent")
        except OSError as error:
            self.skipTest(f"Cannot create symlinks: {error}")
        with self.assertRaises(ValueError):
            pool.export(self.out, self.root)
        self.assertFalse((outside / "absent").exists())
        fixture = outside / "row.json"
        fixture.write_text(json.dumps([example("linked")]))
        link = self.generated / "link.json"
        link.symlink_to(fixture)
        with self.assertRaises(ValueError):
            list(pool.records(self.root))
        link.unlink()
        self.generated.rmdir()
        self.generated.symlink_to(outside, target_is_directory=True)
        with self.assertRaises(ValueError):
            list(pool.records(self.root))


if __name__ == "__main__":
    unittest.main()
