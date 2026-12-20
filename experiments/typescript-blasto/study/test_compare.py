"""Offline regression checks for matched inputs and the static-only boundary."""
from copy import deepcopy
import unittest
from unittest.mock import patch

import collect
import compare
import four_way
import typescript_control as control


class Comparison(unittest.TestCase):
    def test_frozen(self):
        control.verify()
        for new, old in zip(compare.REAL.values(), collect.tasks(), strict=True):
            self.assertEqual(new["id"], old["id"])
            self.assertEqual(new["cases"], old["cases"])
            self.assertEqual([p[0] for p in new["params"]], [p[0] for p in old["params"]])
            model = next(iter(collect.MODELS))
            req = control.request(model, new)
            base = collect.request(model, "familiar", old)
            self.assertEqual({k: v for k, v in req.items() if k != "messages"},
                             {k: v for k, v in base.items() if k != "messages"})
            hidden = deepcopy(new)
            if new["skill"] == "read":
                hidden["cases"][0][1] = "hidden"
            else:
                hidden.update(source="hidden", cases=[])
            self.assertEqual(control.request(model, hidden), req)
        with patch.object(control, "GUIDE", "changed"), self.assertRaises(ValueError):
            control.verify()

    def test_replay_preserves_answers(self):
        original = {}
        for row, source in compare.blasto_rows():
            key = row["model"], row["id"]
            if row["arm"] == "familiar":
                original[key] = (row, source)
            elif row["arm"] == "expanded":
                self.assertEqual(original[key], (dict(row, arm="familiar"), source))
        self.assertEqual(len(original), 576)

    @patch("score.compiler", side_effect=AssertionError("unexpected compilation"))
    @patch("score.evaluate", side_effect=AssertionError("unexpected execution"))
    def test_static_is_not_behavior(self, evaluate, compiler):
        # The unchanged faulty line is well-typed. This must never earn a
        # behavioral repair score, even when it satisfies the contract.
        task = compare.REAL["repair-switch"]
        bad = task["broken"].splitlines()[task["line"] - 1]
        row = dict(id=task["id"], arm="typescript", skill="repair", reply=bad, finish_reason="stop")
        rows = [row, dict(row, reply=task["source"]), dict(row, finish_reason="length")]
        compare.check_typescript(rows)
        self.assertTrue(row["contract"])
        self.assertEqual(rows[1]["error"], "invalid_edit")
        self.assertEqual(rows[2]["error"], "truncated")
        for result in rows:
            self.assertTrue(set(four_way.EXECUTED).isdisjoint(result))

    def test_saved_results(self):
        replay = four_way.lines(collect.HERE / "replay.jsonl")
        real = four_way.lines(collect.HERE / "typescript.jsonl")
        rows = list(four_way.load(replay, real))
        result = four_way.group(rows)
        self.assertEqual(len(result), 72)
        self.assertEqual(sum(len(b) for b in result.values()), 2304)
        for malformed in (rows[1:], rows + rows[:1]):
            with self.assertRaises(ValueError):
                four_way.group(malformed)
        built = next(r for r in rows if r.get("compiled"))
        invalid = next(r for r in rows if r["arm"] == "typescript" and r.get("checked") is False)
        for old, new in ((built, dict(wasi_cases=[])), (invalid, dict(types=True))):
            with self.assertRaises(ValueError):
                four_way.group([dict(r, **new) if r is old else r for r in rows])
        candidate = next(r for r in real if r["skill"] == "write")
        for change in (dict(prompt_sha256="mismatch"), dict(correct=True), dict(behavior=False)):
            with self.assertRaises(ValueError):
                list(four_way.load([], [dict(candidate, **change)]))


if __name__ == "__main__":
    unittest.main()
