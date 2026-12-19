"""Offline tests. No model requests, generated program execution or checkout edits."""

from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from measure import corrections, repair, validate, writing_source
from report import decide, observed_marker, outcomes, paired
from study import ARMS, HEADER, PLAN, cases, digest, encode, request, variant, verify


class StudyTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tasks = verify()

    def test_single_change(self):
        for key, (row, _) in self.tasks.items():
            skill = key.split("/")[0]
            arrow, colon = [request(skill, row, a) for a in ARMS]
            for before, after in zip(arrow["messages"], colon["messages"]):
                self.assertEqual(before["content"].replace(") -> ", "): "), after["content"])
            if skill == "writing":
                self.assertEqual(arrow["messages"][1]["content"],
                                 PLAN["prompts"][skill]["prefix"] + row["task"])
            if skill == "repair":
                self.assertEqual(arrow["messages"][1]["content"].count(") ? "), 1)
        for invalid in ('fn f() -> u32 {\n 1\n}\n// -> ', 'fn main() { print("->") }'):
            with self.assertRaises(ValueError):
                variant(invalid, "colon")

    def test_repair_boundaries(self):
        for key, (row, _) in self.tasks.items():
            if not key.startswith("repair/"):
                continue
            header = HEADER.search(row["source"])[0]
            for arm, other in (ARMS, ARMS[::-1]):
                line = variant(header, arm)
                self.assertEqual(repair(row, arm, line + "\n"),
                                 ("exact", variant(row["source"], arm)))
                spaced = line.replace(")", ")\t", 1)
                self.assertEqual(repair(row, arm, spaced)[0], "spacing")
                self.assertEqual(repair(row, arm, variant(header, other)), ("wrong_separator", None))
                for bad in (line+"\n\n", " "+line, line+"//", line+"\ntest x() == 1",
                            line.replace("{", "!pure {"), line+"\r\n", line.replace("fn", "function")):
                    self.assertEqual(repair(row, arm, bad), ("collateral", None))

    def test_complete_pairs_only(self):
        with self.assertRaises(ValueError):
            validate([], "reading")
        rows = [dict(key=k, arm=a, request=p["requests"][a], text="", prompt=1, completion=1)
                for k, p in PLAN["pairs"].items() if k.startswith("reading/") for a in ARMS]
        validate(rows, "reading")
        with self.assertRaises(KeyError):
            validate(rows + rows[:1], "reading")
        rows[0]["request"] = rows[1]["request"]
        with self.assertRaises(ValueError):
            validate(rows, "reading")

    def test_pair_direction(self):
        values = [(True, False), (True, True), (False, True), (False, False), (False, True)]
        items = {i: {a: dict(prompt=10, completion=2, ok=x) for a, x in zip(ARMS, v)}
                 for i, v in enumerate(values)}
        result = paired(items, "ok")
        self.assertEqual(result["gains"], [2, 4])
        self.assertEqual(result["losses"], [0])
        self.assertEqual(result["both"], result["neither"])
        self.assertEqual(result["colon"]["tokens_per_success"], 20)
        self.assertEqual(result["sign_p"], 1)

    def test_writing_requires_both_targets_and_helper(self):
        key = "writing/cards/tiles"
        row = self.tasks[key][0]
        code = row["source"]
        self.assertEqual(writing_source("```blasto\n" + code + "\n```"), code)
        runs = [dict(status=0, stdout=out+"\n", stderr="") for _, out in cases(row)]
        target = dict(build=True, tests=None, failed={}, outputs_sha256=digest(encode(runs)))
        runs[-1] = dict(status=0, stdout="wrong", stderr="")
        failed = dict(target, failed={"4": runs[-1]}, outputs_sha256=digest(encode(runs)))
        evidence = dict(sha256=digest(code), native=target, wasi=target, called=True,
                        signatures=sorted(line[:-2] for line in code.splitlines() if line.startswith("fn ")))
        self.assertTrue(outcomes(row, "arrow", code, evidence)["complete"])
        for delta in (dict(called=False), dict(signatures=[]), dict(wasi=dict(build=False)),
                      dict(native=dict(target, tests=False)), dict(wasi=failed)):
            result = outcomes(row, "arrow", code, evidence | delta)
            self.assertFalse(result["complete"])
            self.assertEqual(result["disagreement"], "wasi" in delta or "native" in delta)

    def test_decision_and_family_threshold(self):
        reading = dict(net=0, colon={"success": 26})
        corrected = dict(net=4, colon={"success": 26},
                         gains=["writing/cards/"+k for k in ("tiles", "rides", "bottles", "receipt")])
        result = dict(reading=reading, repair=dict(net=0, target_differences=[]),
                      writing=dict(net=1, after_one_pass=corrected, target_differences=[]))
        self.assertEqual(decide(result), "defer")
        corrected["gains"][-1] = "writing/cards/headline"
        self.assertEqual(decide(result), "advance for independent confirmation")
        reading["net"] = -1
        self.assertEqual(decide(result), "defer")
        corrected["net"] = -4
        self.assertEqual(decide(result), "keep arrow")

    def test_marker_is_descriptive(self):
        row = self.tasks["writing/cards/tiles"][0]
        for arm in ARMS:
            self.assertEqual(observed_marker(row, variant(row["source"], arm)), arm)
        self.assertEqual(observed_marker(row, "!pure fn area(x: u32) -> u32 {"), "arrow")
        self.assertEqual(observed_marker(row, row["source"].replace(" -> u32", "")), "other_or_missing")
        self.assertEqual(observed_marker(row, '// fn area() -> str'), "unclassified")

    def test_edits_bind_to_exact_source(self):
        row = dict(key="writing/cards/tiles", arm="arrow")
        raw = row | dict(text="éx")
        first = dict(sha256=digest(raw["text"]), edits=[dict(start=2, end=3, replace="y")])
        edit = row | dict(first=first)
        self.assertEqual(list(corrections([raw], [edit]))[0][-1], "éy")
        with self.assertRaises(ValueError):
            list(corrections([raw | dict(text="changed")], [edit]))


if __name__ == "__main__":
    unittest.main()
