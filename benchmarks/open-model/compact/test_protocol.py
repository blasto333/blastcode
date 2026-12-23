"""Check the frozen requests and fixtures without collecting or running replies."""
import json
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import infer


class Protocol(unittest.TestCase):
    def test_freeze(self):
        infer.verify()
        with patch.object(infer, "ADAPTER", "0" * 64):
            with self.assertRaises(ValueError):
                infer.verify()

    def test_held_out_programs(self):
        root = HERE.parent
        files = [root / name for name in ("train.json", "read-train.json", "text-train.json",
                                          "focus-train.json")]
        files.extend((root / "training-v2").glob("*/*.json"))
        seen = {row["source"].strip(): path.name
                for path in files for row in json.loads(path.read_bytes())}
        for skill in ("read", "write"):
            for row in infer.tasks(skill):
                source = row["source"].strip()
                self.assertIsNone(seen.get(source), f"{row['id']} repeats {seen.get(source)}")
                seen[source] = row["id"]
                if skill == "write":
                    self.assertEqual(len(row["cases"]), 5)
                    self.assertEqual(len({tuple(args) for args, _ in row["cases"]}), 5)
                    for args, _ in row["cases"]:
                        self.assertEqual(len(args), len(row["params"]))

    def test_no_answers_in_requests(self):
        before = infer.design()["requests"]
        rows = {skill: infer.tasks(skill) for skill in ("read", "write")}
        for row in rows["read"]:
            row["expected"] = "hidden output"
        for row in rows["write"]:
            row["source"] = "hidden reference"
            row["cases"] = [[["hidden input"] * len(args), "hidden output"]
                            for args, _ in row["cases"]]
        with patch.object(infer, "tasks", rows.__getitem__):
            self.assertEqual(infer.design()["requests"], before)

    def test_paired_prompts(self):
        base = {(arm, skill, key): body for arm, skill, key, body in infer.cells("qwen15")}
        sources = {r["id"]: r["source"] for r in infer.tasks("write")}
        path = HERE / "llms.txt"
        self.assertIn("https://github.com/blastoinc/blasto", path.read_text())
        archived = infer.archived_bytes(path)
        self.assertEqual(infer.digest(archived), json.loads(infer.PROTOCOL.read_bytes())["files"]["llms.txt"])
        public = archived.decode()
        for arm, skill, key, body in infer.cells("qwen15", adapter=True):
            with self.subTest(task=key):
                self.assertEqual(arm, "adapter")
                self.assertEqual(body, base["compact", skill, key])
                guide, prompt = json.loads(body)["messages"]
                self.assertEqual(guide["role"], "system")
                self.assertEqual(prompt["role"], "user")
                system, user = json.loads(base["public", skill, key])["messages"]
                self.assertEqual(system, {"role": "system", "content": public})
                if skill == "read":
                    examples = json.loads(base["examples", skill, key])["messages"]
                    self.assertEqual(examples[1], prompt)
                    self.assertNotEqual(examples[0], guide)
                else:
                    self.assertEqual(user, prompt)
                    header, task = json.loads(base["header", skill, key])["messages"]
                    self.assertEqual(header, guide)
                    line = next(s for s in sources[key].splitlines() if s.startswith("fn main("))
                    suffix = "\nStart main with this line:\n" + line
                    self.assertEqual(task["content"], prompt["content"] + suffix)


if __name__ == "__main__":
    unittest.main()
