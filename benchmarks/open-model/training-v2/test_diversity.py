"""Offline checks for the training-only inventory."""
import json
from pathlib import Path
from runpy import run_path
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest


SCRIPT = Path(__file__).resolve().with_name("diversity.py")
API = run_path(str(SCRIPT))
shape = API["shape"]


def cli(*args):
    return subprocess.run([sys.executable, "-I", "-B", SCRIPT, *args],
                          capture_output=True, text=True, timeout=20)


def candidate(key, divisor):
    source = f"function main(n: u32): void {{ console.log((n % {divisor}) + 3); console.log(n / {divisor}); }}"
    task = f"Read a u32. Print its remainder after division by {divisor} plus 3, then the quotient."
    return dict(id=key, source=source, task=task, cases=[[["5"], "8\n0"]])


class Diversity(unittest.TestCase):
    def test_identifier_reuse_literals_comments_and_order(self):
        first = 'function main(day: u32, hour: u32): void { console.log("day // ", day * 24 + hour); }'
        renamed = r'''// New units and label
            function main(boxes:u32, loose:u32):void{
                console.log("say \"//\" now", boxes*12+loose); // ignore console.log(99)
            }'''
        self.assertEqual(shape(first), shape(renamed))
        self.assertEqual(shape('console.log(`raw //\n"quotes" `)'), shape('console.log("label")'))
        self.assertEqual(shape("console.log(true)"), shape("console.log(false)"))
        self.assertNotEqual(shape(first), shape(first.replace("day * 24 + hour", "hour * 24 + day")))
        self.assertNotEqual(shape(first), shape(first.replace("+ hour", "+ day")))
        self.assertNotEqual(shape("name.toLowerCase()"), shape("name.toUpperCase()"))
        self.assertNotEqual(shape("price / 2"), shape("price % 2"))

    def test_baseline_cli(self):
        out = cli()
        self.assertEqual(out.returncode, 0, out.stderr)
        report = json.loads(out.stdout)
        self.assertEqual(report["baseline"], dict(programs=496, cases=1225, pairs=976,
                                                  distinct_sources=496, shapes=289))
        self.assertEqual(report["pilots"]["pairs"], 784)
        self.assertEqual(report["extra_v2"]["new_shapes"], 96)
        self.assertEqual(report["datasets"]["focus-train.json"]["shapes"], 51)
        self.assertEqual(report["exact_duplicates"], [])
        self.assertNotIn("candidates", report)

    def test_screen_candidates_against_both_groups_and_each_other(self):
        def original(path):
            return json.loads((API["ROOT"] / path).read_bytes())[0]

        pilot, extra = original("focus-train.json"), original(API["EXTRA"][0])
        exact = dict(pilot, id="same", source=" \n" + pilot["source"] + "  ")
        similar = dict(extra, id="similar", source="// Other label\n" + extra["source"])
        fresh = candidate("new", 9)
        second = candidate("variant", 6)
        with TemporaryDirectory() as folder:
            path = Path(folder) / "rows.json"
            path.write_text(json.dumps([fresh]))
            self.assertEqual(cli("--candidates", path).returncode, 0)
            rows = [fresh, exact, similar, second]
            path.write_text(json.dumps(rows))
            out = cli("--candidates", path)
            self.assertEqual(out.returncode, 1, out.stderr)
            result = json.loads(out.stdout)["candidates"]
            self.assertEqual(result["new_shapes"], 1)
            self.assertEqual(result["exact_duplicates"],
                             [["candidates:same", "focus-train.json:" + pilot["id"]]])
            groups = result["shape_overlaps"]
            self.assertEqual(len(groups), 3)
            self.assertIn(["candidates:new", "candidates:variant"], groups)
            self.assertIn(["candidates:similar", API["EXTRA"][0] + ":" + extra["id"]], groups)
            path.write_text(json.dumps(rows[::-1]))
            self.assertEqual(API["audit"](path)["candidates"], result)
            path.write_text(json.dumps([fresh, second]))
            self.assertEqual(cli("--candidates", path).returncode, 1)
            path.write_text(json.dumps([fresh, dict(fresh, id="copy")]))
            self.assertEqual(API["audit"](path)["candidates"]["exact_duplicates"],
                             [["candidates:copy", "candidates:new"]])

    def test_malformed_input(self):
        good = candidate("q", 9)
        with TemporaryDirectory() as folder:
            path = Path(folder) / "rows.json"
            for invalid in [[], {}, [None], [good, good], [dict(good, source="// only")],
                            [dict(good, task=None)], [dict(good, cases=[])],
                            [dict(good, cases=[[[5], "8"]])], [dict(good, cases=good["cases"] * 2)]]:
                path.write_text(json.dumps(invalid))
                with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                    API["load"](path, "candidates")
            path.write_text('[{"id":"new","id":"again"}]')
            with self.assertRaisesRegex(ValueError, "duplicate JSON field"):
                API["load"](path, "candidates")
            path.write_text("{")
            out = cli("--candidates", path)
            self.assertEqual(out.returncode, 2)
            self.assertNotIn("Traceback", out.stderr)


if __name__ == "__main__":
    unittest.main()
