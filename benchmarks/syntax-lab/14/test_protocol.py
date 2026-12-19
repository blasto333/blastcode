"""Check the paired inputs without a server, compiler or generated programs."""
import json
import re
import unittest

from collect import DATA, PLAN, fixtures, requests
from dialect import render


class Protocol(unittest.TestCase):
    def test_pairs(self):
        rows = fixtures()
        batch = list(requests())
        self.assertEqual(len(batch), 20)
        for i in range(0, len(batch), 2):
            first, second = batch[i:i + 2]
            a, b = first[0], second[0]
            self.assertEqual(a["arm"], "get" if i % 4 else "bracket")
            self.assertEqual((a["id"], a["skill"]), (b["id"], b["skill"]))
            pair = {meta["arm"]: payload for meta, payload in (first, second)}
            self.assertEqual(re.sub(rb"\.get\((\w+)\)", rb"[\1]", pair["get"]), pair["bracket"])
            for meta, payload in (first, second):
                row = rows[meta["id"]]
                skill = meta["skill"]
                case = PLAN["cases"][meta["id"]]
                request = json.loads(payload)
                system, user = request["messages"]
                self.assertEqual((system["role"], user["role"]), ("system", "user"))
                self.assertIn(PLAN["arms"][meta["arm"]], system["content"])
                prefix = PLAN["prompts"][skill]["user"]
                if skill == "writing":
                    self.assertEqual(user["content"], prefix + row["task"])
                elif skill == "repair":
                    damaged = row["source"].replace(case["rhs"], "???")
                    self.assertEqual(user["content"], prefix + "\n\n" + damaged.rstrip())
                    self.assertEqual(damaged.count("???"), 1)
                else:
                    source = render(row["source"], meta["arm"])
                    index = case["main"].split(":")[0]
                    self.assertEqual(user["content"], prefix + "\n\n" + source.rstrip()
                                     + f"\n{index} = {row['args'][0]}\nOutput:")

    def test_training_excluded(self):
        rows = fixtures()
        training = [row for f in DATA.rglob("*.json") if "train" in str(f.relative_to(DATA))
                    for row in json.loads(f.read_bytes())]
        self.assertEqual(len(training), 496)
        for field in ("task", "source"):
            known = {r[field].strip() for r in training}
            for row in rows.values():
                if field in row:
                    self.assertNotIn(row[field].strip(), known)


if __name__ == "__main__":
    unittest.main()
