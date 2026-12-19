"""Offline tests of answer boundaries, protection and paired scoring."""
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from experiment import ARMS, PRIMARY, REPEAT, digest, encode, frozen, request, select
from measure import batch, candidate
from score import collect, compute, outputs, paired, reading, signature, summarize, wilson


def answer(text, finish="stop"):
    return {"text": text, "finish": finish}


class Scoring(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rows = {r["id"]: r for r in select()[0]}

    def test_messages(self):
        plan = frozen()
        for task in plan["tasks"]:
            row = self.rows[task["id"]]
            for arm in ARMS:
                payload = request(plan, task, arm)
                self.assertEqual(digest(encode(payload)), task["request_sha256"][arm])
                system, user = payload["messages"]
                self.assertNotIn("test cost", system["content"])
                if row["skill"] == "writing":
                    self.assertEqual(task["user"]["semicolon"], task["user"]["newline"])
                    self.assertTrue(user["content"].endswith(row["task"]))
                    self.assertNotIn(row["source"].strip(), user["content"])
                if row["skill"] == "repair":
                    self.assertEqual(sum(line.strip() == "???" for line in user["content"].splitlines()), 1)
                    self.assertNotIn(row["source"].strip(), user["content"])

    def test_repeat_identity_and_request_hash(self):
        # Use interrupted fixture reservations only, without contacting either model.
        plan = frozen()
        task = plan["tasks"][0]
        plan["tasks"] = [task]
        rows = [self.rows[task["id"]]]
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)
            for arm in ARMS:
                path = work / f"reading-{arm}-{task['id']}.json"
                stub = dict(skill="reading", id=task["id"], arm=arm, model=REPEAT,
                            request_sha256=digest(encode(request(plan, task, arm, REPEAT))))
                path.write_text(encode(stub))
            collect(plan, rows, work, None, work, ("reading",), REPEAT)
            report = compute(plan, rows, work, ("reading",), REPEAT)
            self.assertEqual(report["repeat_model"], REPEAT)
            self.assertEqual(report["reading"]["newline"]["unfinished"], 1)
            with self.assertRaisesRegex(ValueError, "answer identity"):
                compute(plan, rows, work, ("reading",), PRIMARY)
            with self.assertRaisesRegex(ValueError, "answer identity"):
                batch(plan, work, "reading", arm, PRIMARY)
            stub["request_sha256"] = task["request_sha256"][arm]
            path.write_text(encode(stub))
            with self.assertRaisesRegex(ValueError, "request hash"):
                batch(plan, work, "reading", arm, REPEAT)

    def test_exact_output(self):
        for ok in ("A B", "A B\n"):
            self.assertTrue(reading(answer(ok), "A B"))
        for wrong in ("A B\r\n", " A B", "A B\n\n", "A  B", "```\nA B\n```"):
            self.assertFalse(reading(answer(wrong), "A B"))
        self.assertFalse(reading(answer("A B", "length"), "A B"))

    def test_repair_scope(self):
        row = self.rows["proof"]
        expected = "    print(word);"
        for arm, line in zip(ARMS, [expected, expected[:-1]]):
            for code in (line, line + "\n", "```blasto\n" + line + "\n```"):
                info, restored = candidate(row, arm, answer(code))
                self.assertTrue(info["exact"])
                self.assertEqual(restored, row["source"])
            info, restored = candidate(row, arm, answer(line.lstrip()))
            self.assertFalse(info["exact"])
            self.assertTrue(restored)
            for bad in ("", "// only a comment", "}", line + "\n// changed", line + "\ntest a == b",
                        line + " print(word)", row["source"]):
                self.assertIsNone(candidate(row, arm, answer(bad))[1])
            self.assertIsNone(candidate(row, arm, answer(line, "length"))[1])
        copy, code = candidate(row, "semicolon", answer(row["source"]))
        self.assertTrue(copy["whole_copy"])
        self.assertFalse(copy["exact"])
        self.assertIsNone(code)
        self.assertEqual(candidate(row, "semicolon", answer("print(word)"))[0]["missing_delimiters"], 1)
        self.assertEqual(candidate(row, "newline", answer("print(word);"))[0]["unexpected_semicolons"], 1)

    def test_targets_and_signatures(self):
        row = self.rows["birdcall"]
        functions = [{"name": "main", "signature": "fn main(first: str, second: str)"},
                     {"name": "chirp", "signature": "fn chirp(sound: str) -> str !pure"}]
        runs = [{"exit": 0, "out": want + "\n"} for _, want in row["cases"]]
        key = digest(encode([row["source"], [a for a, _ in row["cases"]]]))
        execution = {"input_sha256": key, "functions": functions, "error": None, "check": True,
                     "native": {"build": True, "runs": runs}, "wasi": {"build": True, "runs": runs[:]}}
        self.assertTrue(signature(row, execution))
        self.assertTrue(outputs(row, row["source"], execution)["all_outputs"])
        joined = {"exit": 0, "out": row["cases"][0][1].replace("\n", "") + "\n"}
        for target in ("native", "wasi"):
            execution[target]["runs"][0] = joined
        self.assertEqual(outputs(row, row["source"], execution)["collapsed_output_inputs"], [1])
        self.assertFalse(outputs(row, row["source"], execution)["all_outputs"])
        functions[1]["signature"] = "fn chirp(sound: str) -> str"
        self.assertFalse(signature(row, execution))
        functions.pop()
        self.assertFalse(signature(row, execution))
        execution["wasi"]["runs"][0] = {"exit": 1, "out": runs[0]["out"]}
        result = outputs(row, row["source"], execution)
        self.assertFalse(result["all_outputs"])
        self.assertTrue(result["disagreement"])
        with self.assertRaises(ValueError):
            outputs(row, row["source"] + " ", execution)

    def test_interrupted(self):
        reply = {"finish": "interrupted", "text": None, "usage": None}
        self.assertFalse(reading(reply, ""))
        row = self.rows["proof"]
        info, code = candidate(row, "newline", reply)
        self.assertIsNone(code)
        records = {(row["id"], arm): {"answer": reply} for arm in ARMS}
        report = summarize([row], records, {key: dict(info, passed=False) for key in records})
        self.assertEqual(report["paired"]["passed"]["neither"], 1)
        self.assertEqual(report["newline"]["unfinished"], 1)
        self.assertIsNone(report["semicolon"]["tokens_per_success"])

    def test_zero_success_uncertainty(self):
        self.assertEqual(wilson(0, 32), [0, 0.1072])
        self.assertEqual(wilson(32, 32), [0.8928, 1])

    def test_pairs(self):
        data = {(i, a): {"passed": i in wins} for i in range(5)
                for a, wins in zip(ARMS, ({1, 2}, {2, 3, 4}))}
        self.assertEqual(paired(range(5), data, "passed"),
                         dict(both=1, neither=1, gains=[3, 4], losses=[1], net=1, paired_p=1))


if __name__ == "__main__":
    unittest.main()
