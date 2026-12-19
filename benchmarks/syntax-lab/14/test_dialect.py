"""Offline syntax checks. No generated answers are executed."""
import json
from pathlib import Path
import unittest

from dialect import checked_only, lower, render


DATA = Path(__file__).resolve().parents[2] / "open-model"
GUARD = 'if let item = items[i] { item } else { "missing" }'


class Dialect(unittest.TestCase):
    def test_snapshot_round_trip_and_cross_rejection(self):
        for dataset, name, index in (
            ("blind-reading", "hike", "index"),
            ("cards-reading", "trail", "stop"),
            ("fresh-reading", "bays", "bay"),
            ("paired-reading", "locker", "number"),
            ("blind-writing", "weekday", "index"),
        ):
            rows = json.loads((DATA / f"{dataset}.json").read_text())
            source = next(row["source"] for row in rows if row["id"] == name)
            for arm, other in (("bracket", "get"), ("get", "bracket")):
                with self.subTest(name=name, arm=arm):
                    candidate = render(source, arm)
                    expected = source if arm == "bracket" else source.replace(f"[{index}]", f".get({index})")
                    self.assertEqual(candidate, expected)
                    self.assertEqual(checked_only(candidate, arm, index), source)
                    with self.assertRaises(ValueError):
                        lower(candidate, other)

    def test_only_guard_changes(self):
        data = (
            '// if let x = y.get(a)\n'
            r'print("escaped \" // items[i] } .get(")' '\n'
            'print("""if let s = y[0] {\n// .get( """)\n'
            'let v = items[i];\n'
        )
        self.assertEqual(render(data + GUARD, "get"), data + GUARD.replace("[i]", ".get(i)"))
        self.assertEqual(lower(render(data + GUARD, "get"), "get"), data + GUARD)
        self.assertEqual(
            lower(GUARD.replace("[i]", ". // method\nget( i )"), "get"),
            GUARD.replace("[i]", " // method\n[ i ]"),
        )

    def test_reject_unsafe_bypasses(self):
        for arm in ("bracket", "get"):
            source = render(GUARD, arm)
            for unsafe in ("items[i]", "(items)[i]", "[1,2][i]", 'fail("no")'):
                with self.subTest(arm=arm, unsafe=unsafe), self.assertRaises(ValueError):
                    checked_only(source.replace('"missing"', unsafe), arm)
            with self.assertRaises(ValueError):
                checked_only(source, arm, "j")
            with self.assertRaises(ValueError):
                lower("print(items[i])", arm)
            with self.assertRaises(ValueError):
                lower("print(items.get(i)) " + source, arm)

    def test_subset(self):
        for arm in ("bracket", "get"):
            guard = render(GUARD, arm)
            for bad in (guard + guard, guard.split("else")[0], guard.replace('"missing"', "// value\n"),
                        guard[:-1], guard.replace("item =", "mut item ="), '"""' + guard, '"oops\n' + guard):
                with self.subTest(arm=arm, bad=bad), self.assertRaises(ValueError):
                    lower(bad, arm)
            for arg in ("", "-1", "i + 1", "i, j", "other[0]", "f()", '"i"'):
                with self.subTest(arm=arm, arg=arg), self.assertRaises(ValueError):
                    lower(render(GUARD.replace("[i]", "[123]"), arm).replace("123", arg), arm)
        for call in ("items.get()", "items.get(i).get(i)", "r.items.get(i)", "items[i].get(i)"):
            with self.assertRaises(ValueError):
                lower(GUARD.replace("items[i]", call), "get")


if __name__ == "__main__":
    unittest.main()
