"""Exercise project navigation offline with a synthetic map and a mock CLI."""
import json
import os
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import context


class Navigation(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.cli = self.root / "blasto"
        self.saved = self.root / "blasto-map.json"
        self.file = self.root / "a.blasto"
        self.file.write_bytes(b"function main(): void {}\r\n")
        (self.root / "z.blasto").touch()
        (self.root / "private.txt").touch()
        self.data = dict(schema="blasto.map.v1", ok=True, files=2, skipped=[], matches=[
            dict(file="z.blasto", name="main", kind="function", signature="function main(): void"),
            dict(file="a.blasto", name="Item", kind="record"),
            dict(file="a.blasto", name="cost", kind="function", signature="function cost(n: u32): u32"),
            dict(file="a.blasto", name="cart.add", kind="function",
                 signature="function cart.add(items: string[]): string"),
        ])
        run = patch.object(context.subprocess, "run")
        self.run = run.start()
        self.addCleanup(run.stop)

    def test_same_navigation_without_metadata(self):
        self.data["matches"][2].update(notes="hidden", source="hidden", related={"tests": [41]})
        self.saved.write_text(json.dumps(self.data))
        self.assertEqual(context.index(self.root, "files"), "a.blasto\nz.blasto")
        saved = context.index(self.root, "saved", self.cli)
        self.assertEqual(saved, "a.blasto | function cart.add(items: string[]): string"
                                " | function cost(n: u32): u32\nz.blasto")
        self.run.assert_not_called()
        self.data["matches"].reverse()
        self.run.return_value.returncode = 0
        self.run.return_value.stdout = json.dumps(self.data)
        self.assertEqual(context.index(self.root, "cli", self.cli), saved)
        self.assertEqual(self.run.call_args.args[0], [str(self.cli), "map", str(self.root), "--json"])
        self.assertEqual(set(self.run.call_args.kwargs["env"]), {"HOME"})

    def test_preflight(self):
        report = dict(schema="blasto.map.v1", ok=True, files=2, checked=True)
        self.run.return_value.returncode = 0
        self.run.return_value.stdout = json.dumps(report)
        context.check(self.root, self.cli)
        self.assertEqual(self.run.call_args.args[0],
                         [str(self.cli), "map", str(self.root), "--check", "--json"])
        for status, data in [(1, report), (0, dict(report, checked=False)), (0, dict(report, ok=False))]:
            self.run.return_value.returncode = status
            self.run.return_value.stdout = json.dumps(data)
            with self.assertRaises(ValueError):
                context.check(self.root, self.cli)

    def test_invalid_indexes(self):
        with self.assertRaises(ValueError):
            context.index(self.root, "unknown")
        with self.assertRaises(ValueError):
            context.index(self.root, "cli")
        matches = self.data["matches"]
        for update in (dict(skipped=["z.blasto"]), dict(files=1), dict(matches=matches[1:]),
                       dict(matches=[*matches, dict(matches[0], file="../z.blasto")]),
                       dict(matches=[*matches, dict(matches[2], signature="function cost(): u32\nsecret")])):
            self.saved.write_text(json.dumps(self.data | update))
            with self.assertRaises(ValueError):
                context.index(self.root, "saved")
        self.run.assert_not_called()

    def test_rejects_stale_or_untrusted_signatures(self):
        for signature in ("fn cost(n: u32) -> u32 !pure", "function other(n: u32): u32",
                          "function cost(n: u32): u32 // hidden", "function cost([invalid]): u32",
                          "function cost(n: u32 = 7): u32", "function cost(n: u32): u32\n"):
            with self.subTest(signature=signature), self.assertRaises(ValueError):
                self.data["matches"][2]["signature"] = signature
                self.saved.write_text(json.dumps(self.data))
                context.index(self.root, "saved")

    def test_exact_selection(self):
        (self.root / "folder.blasto").mkdir()
        (self.root / "folder.blasto/nested.blasto").touch()
        (self.root / "link.blasto").symlink_to(self.file)
        os.link(self.root / "private.txt", self.root / "hard.blasto")
        self.assertEqual(context.index(self.root, "files"), "a.blasto\nz.blasto")
        self.assertEqual(context.open_file(self.root, "  a.blasto\n"), "function main(): void {}\r\n")
        for selection in ("", "private.txt", "folder.blasto", "folder.blasto/nested.blasto",
                          "../a.blasto", "./a.blasto", "link.blasto", "hard.blasto", str(self.file),
                          "A.blasto", "a.blasto\nz.blasto", "a.blasto\0", "`a.blasto`"):
            with self.subTest(selection=selection), self.assertRaises(ValueError):
                context.open_file(self.root, selection)
        self.run.assert_not_called()

    def test_limit_in_bytes(self):
        self.file.write_bytes("é".encode() * 4096)
        self.assertEqual(len(context.open_file(self.root, self.file.name)), 4096)
        self.file.write_bytes(self.file.read_bytes() + b"x")
        with self.assertRaisesRegex(ValueError, "byte limit"):
            context.open_file(self.root, self.file.name)


if __name__ == "__main__":
    unittest.main()
