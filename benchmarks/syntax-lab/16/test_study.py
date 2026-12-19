"""Scoring invariants. No model, compiler or Docker."""
from copy import deepcopy
from unittest import TestCase, main
from unittest.mock import patch

from execute import candidate, success
from freeze import encoded, verify
from report import paired, preserved, outcome, score
from review import apply, code
import study as s
import json


class StudyTests(TestCase):
    def test_freeze(self):
        verify()

    def test_reading(self):
        item = next(s.cells())
        key, _, row, lang = item
        ref = row["source"]
        case = [0, row["expected"] + "\n", ""]
        control = dict(program=s.digest(ref), build=[0, 0], runs=[case, case])
        reply = dict(key=key, request=json.loads(
            (s.HERE / "protocol.json").read_bytes())["request_sha256"][key],
            prompt=1, completion=1, finish="stop")
        for suffix in ("", "\n", "\n\n", " ", "\r\n"):
            reply["text"] = row["expected"] + suffix
            self.assertEqual(score(item, reply, {"control": control})["passed"], suffix in ("", "\n"))
        reply.update(finish="length", text=row["expected"])
        self.assertFalse(score(item, reply, {"control": control})["passed"])

    def test_damage(self):
        for _, skill, row, lang in s.cells():
            if skill != "repair":
                continue
            ref = s.reference(skill, row, lang)
            broken, n = s.damage(ref, lang)
            self.assertTrue(preserved(broken, ref, lang))
            self.assertEqual(len(ref), len(broken)+1)
            self.assertFalse(preserved(ref+"\n", ref, lang))
            self.assertFalse(preserved(" "+ref, ref, lang))
            self.assertTrue(ref.splitlines()[n].rstrip(";").endswith(")"))

    def test_extract(self):
        self.assertEqual(code("```rust\n x\n```"), " x\n")
        self.assertEqual(code(" x\n\n"), " x\n\n")
        self.assertNotEqual(code("explanation\n```\nx\n```"), "x\n")

    def test_evidence(self):
        item = next(i for i in s.cells() if i[1] == "repair" and i[3] == "blasto")
        key, _, row, lang = item
        src = " " + row["source"]
        run = dict(program=s.digest(src), build=[0, 0], runs=[[0, out+"\n", ""] for _, out in row["cases"]]*2)
        review = dict(key=key, source=s.digest(src), verdict="ok")
        result = outcome(item, src, review, run, True)
        self.assertTrue(result["behavior"] and result["collateral"])
        self.assertFalse(result["passed"])
        for bad in ([1, run["runs"][0][1], ""], [0, "", ""], [0, run["runs"][0][1], "warning"]):
            copy = deepcopy(run)
            copy["runs"][0] = bad
            self.assertFalse(success(row, lang, copy))
        review["verdict"] = "reject"
        review["reason"] = "structure"
        self.assertFalse(outcome(item, src, review, run, True)["passed"])

    def test_review_gate(self):
        key, skill, row, lang = item = next(i for i in s.cells() if i[1] == "writing")
        reply = dict(key=key, request=s.digest(encoded(s.request(skill, row, lang))),
                     text="changed", finish="stop")
        with patch("execute.trial") as trial:
            with self.assertRaises(ValueError):
                candidate(item, dict(key=key, source=s.digest("old"), verdict="ok"), reply)
            trial.assert_not_called()

    def test_byte_offsets(self):
        edit = dict(start=2, end=3, replace="!")
        self.assertEqual(apply("é?", [edit]), "é!")
        with self.assertRaises(ValueError):
            apply("é?", [edit, edit])

    def test_discordant(self):
        result = paired(dict(a=True, b=True, c=False), dict(a=True, b=False, c=True))
        self.assertEqual(result["blasto_only"], ["b"])
        self.assertEqual(result["peer_only"], ["c"])
        self.assertEqual(result["two_sided_sign_p"], 1)
        with self.assertRaises(ValueError):
            paired({"x": True}, {"y": False})


if __name__ == "__main__":
    main()
