"""Offline checks. No execution of saved replies."""
import copy
import json
import unittest

from measure import candidate, code, patch, records
from plan import ARMS, HERE, cases, damage, dialect, digest, frozen, inventory, payload
from score import reading_match, results, score, shifts


class AuditTests(unittest.TestCase):
    def test_matched_messages(self):
        plan = frozen()
        selected = inventory()[1]
        self.assertEqual(len(selected), 19)
        self.assertEqual(sum(len(cases(t)) for _, t in selected.values()), 60)
        for skill, key, _ in plan["skill_id_first_arm"]:
            row = selected[key][1]
            dots, call = [payload(row, skill, arm) for arm in ARMS]
            system, user = call["messages"]
            system["content"] = system["content"].replace("range(0, n)", "0..n")
            self.assertNotIn("test cost(", system["content"])
            text = user["content"]
            if skill == "reading":
                text = dialect.convert(text, "range", "dots")
            else:
                text = text.replace("range(start, stop)", "start..stop")
                self.assertIn(row["task"], text)
                self.assertNotIn("fn main(", text)
                if skill == "repair":
                    question, line = text.rsplit("\n", 1)
                    self.assertIn("BROKEN", line)
                    text = question + "\n" + dialect.convert(line, "range", "dots")
            user["content"] = text
            self.assertEqual(call, dots)

    def test_repairs_protect_other_bytes(self):
        selected = inventory()[1]
        for _, row in selected.values():
            if "task" not in row:
                continue
            for arm in ARMS:
                source = dialect.convert(row["source"], "dots", arm)
                header = next(x.strip() for x in source.splitlines() if "for " in x)
                broken = damage(source, arm)
                self.assertNotEqual(source, broken)
                self.assertEqual(patch(source, arm, header), source)
                wrapped = "```blasto\n" + header + "\n```\n"
                self.assertEqual(patch(source, arm, code(wrapped)), source)
                for invalid in (header + " print(0) }", header + "\ntest f(1) == 0",
                                header.replace("for ", "for other"), header[:-2],
                                "```blasto\n" + header, header.replace(" in ", " in 1 + ")):
                    with self.assertRaises(ValueError):
                        patch(source, arm, code(invalid))

    def test_exact_prints(self):
        for reply in ("rice\noats", "rice\noats\n"):
            self.assertTrue(reading_match(reply, "rice\noats"))
        for bad in ("rice\noats\n\n", " rice\noats", "rice\noats ", "rice\r\noats"):
            self.assertFalse(reading_match(bad, "rice\noats"))
        self.assertEqual(shifts("", {"-1": "", "+1": "7\n8\n"}), ["-1"])
        self.assertEqual(shifts("7\n8", {"+1": "7\n8\n"}), [])
        self.assertEqual(shifts("7\n8", {"+1": "7\n8\n"}, True), ["+1"])

    def test_no_credit_for_partial_evidence(self):
        rec = next(r for r in records() if r["skill"] == "writing" and r["id"] == "chant")
        row = inventory()[1]["chant"][1]
        source = candidate(rec, row)
        runs = [dict(status=0, stdout=expected + "\n") for _, expected in cases(row)]
        target = dict(build=True, tests=None, runs=runs)
        item = dict(check=True, error=None, signatures={"main": row["source"].split(" {")[0]},
                    source_sha256=digest(source), native=target, wasi=copy.deepcopy(target))
        review = {"unsafe": [], "loop_does_not_do_work": []}

        def passed(example):
            return score(rec, row, {}, review, {rec["request"]: example})["passed"]

        self.assertTrue(passed(item))
        for field, value in (("build", False), ("tests", False)):
            self.assertFalse(passed(dict(item, wasi=dict(target, **{field: value}))))
        self.assertFalse(passed(dict(item, signatures={"main": "fn main()"})))
        item["wasi"]["runs"][-1]["stdout"] = ""
        self.assertFalse(passed(item))
        rec["finish"] = "length"
        self.assertFalse(passed(item))

    def test_published_totals(self):
        self.assertEqual(json.loads((HERE / "results.json").read_text()), results())


if __name__ == "__main__":
    unittest.main()
