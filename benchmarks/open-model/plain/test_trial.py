"""Check the frozen prompts and recorded controls without running a model or program."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import sys
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import trial

sys.path.insert(0, str(HERE.parent / "training-v2"))
import export_pool

MODELS = ("qwen05", "smol036", "llama1", "llama3", "qwen15", "smol17")
TYPES = {"str": "string", "bool": "boolean"}


def load(name):
    return json.loads((HERE / name).read_bytes())


def main_fields(source):
    (signature,) = re.findall(r"^fn main\(([^)]*)\) \{$", source, re.M)
    return [tuple(param.split(": ")) for param in signature.split(", ")]


def calls_and_literals(source):
    return re.findall(r'"(?:[^"\\]|\\.)*"|\b\d+\b|\btext\.\w+|\b\w+(?=\()', source)


def requests():
    for model in MODELS:
        for arm, skill, key, data in trial.cells(model):
            yield (model, arm, skill, key), data
    for arm, skill, key, data in trial.cells("qwen15", adapter=True):
        yield ("qwen15", arm, skill, key), data


class Trial(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tasks = {"read": load("read.json"), "write": load("write-a.json") + load("write-b.json")}
        cls.rows = {r["id"]: r for rows in cls.tasks.values() for r in rows}
        cls.typed = load("typed.json")
        cls.bodies = {}
        for identity, body in requests():
            if identity in cls.bodies:
                raise ValueError(f"Duplicate request {identity}")
            cls.bodies[identity] = body

    def test_frozen_matrix(self):
        trial.verify()
        self.assertEqual(set(trial.MODELS), set(MODELS))
        expected = set()
        for skill, rows in self.tasks.items():
            for row in rows:
                arms = ["public", "plain"]
                if skill == "write":
                    arms.append("cards")
                if row["category"] != "loop":
                    arms.append("typed")
                expected.update((model, arm, skill, row["id"]) for model in MODELS for arm in arms)
                expected.add(("qwen15", "adapter", skill, row["id"]))
        self.assertEqual(len(self.bodies), 1312)
        self.assertEqual(set(self.bodies), expected)
        pins = {"/".join(k): hashlib.sha256(body).hexdigest() for k, body in self.bodies.items()}
        self.assertEqual(pins, load("protocol.json")["requests"])
        with self.assertRaises(ValueError):
            list(trial.cells("qwen05", adapter=True))

    def test_categories_and_cases(self):
        self.assertEqual(len(self.rows), 64)
        self.assertEqual(Counter(r["category"] for r in self.tasks["read"]),
                         dict(text=8, choice=8, helper=8, loop=8))
        for name in ("write-a.json", "write-b.json"):
            self.assertEqual(Counter(r["category"] for r in load(name)),
                             dict(text=4, choice=4, numbers=4, loop=4))
        for row in self.tasks["write"]:
            with self.subTest(task=row["id"]):
                fields = list(zip(row["names"], row["params"], strict=True))
                self.assertEqual(fields, main_fields(row["source"]))
                signature = ", ".join(f"{n}: {t}" for n, t in fields)
                self.assertRegex(row["task"], r"^Use (?:fn )?main\(" + re.escape(signature) + r"\)\. .+")
                self.assertEqual(len(row["cases"]), 5)
                self.assertEqual(len({tuple(args) for args, _ in row["cases"]}), 5)
                for args, output in row["cases"]:
                    self.assertEqual(len(args), len(fields))
                    if row["category"] == "numbers":
                        self.assertRegex(output, r"^-?\d+\n-?\d+\Z")

    def test_held_out_sources(self):
        # Use the same inventory as training, including nested and top-level batches.
        sources = {row["source"].strip() for row in self.rows.values()}
        self.assertEqual(len(sources), 64)
        pattern = export_pool.diversity.shape
        shapes = {pattern(source) for source in sources}
        for entry in export_pool.records():
            row = entry["row"]
            self.assertFalse(row["source"].strip() in sources, row["id"])
            self.assertFalse(pattern(row["source"]) in shapes, row["id"])

    def test_guides_and_user_messages(self):
        guides = {name: (HERE / path).read_bytes().decode() for name, path in {
            "public": "llms.txt", "focus": "../contexts/focus.txt", "cards": "../contexts/cards.txt",
            "plain": "plain.txt", "typed": "typed.txt"}.items()}
        for arm in ("cards", "plain", "typed"):
            self.assertEqual(guides[arm].count("```blasto\n"), 4)
            self.assertEqual('" #"' in guides[arm], arm == "cards")
        self.assertEqual(calls_and_literals(guides["typed"]), calls_and_literals(guides["plain"]))
        for (model, arm, skill, key), body in self.bodies.items():
            with self.subTest(model=model, arm=arm, task=key):
                row = self.rows[key]
                if arm == "adapter":
                    self.assertEqual(body, self.bodies["qwen15", "plain", skill, key])
                    continue
                guide = arm
                if skill == "read" and arm == "public":
                    user = trial.reading_prompt(row["source"], row["args"])
                elif skill == "read":
                    guide = "focus"
                    source = self.typed[key] if arm == "typed" else row["source"]
                    lines = [source.rstrip()]
                    for (name, ty), arg in zip(main_fields(row["source"]), row["args"], strict=True):
                        value = json.dumps(arg, ensure_ascii=False) if ty == "str" else arg
                        lines.append(f"{name} = {value}")
                    user = "\n".join(lines + ["Output:"])
                else:
                    types = TYPES if arm == "typed" else {}
                    fields = ", ".join(f"{n} ({types.get(t, t)})" for n, t in main_fields(row["source"]))
                    task = row["task"].split("). ", 1)[1]
                    user = trial.writing_prompt({"task": f"Give main these inputs in order, {fields}. {task}"})
                messages = [dict(role="system", content=guides[guide]), dict(role="user", content=user)]
                self.assertEqual(json.loads(body), dict(model=model, temperature=0, seed=42, messages=messages,
                                                        max_tokens=64 if skill == "read" else 384))

    def test_hidden_data_cannot_change_requests(self):
        rows = {"read": [dict(r, expected="hidden answer") for r in self.tasks["read"]],
                "write": [dict(r, source="hidden solution", cases=[[["hidden input"], "hidden output"]])
                          for r in self.tasks["write"]]}
        typed = {key: "hidden translation" if "cases" in self.rows[key] else text
                 for key, text in self.typed.items()}
        read_bytes = Path.read_bytes

        def changed(path):
            return json.dumps(typed).encode() if path == HERE / "typed.json" else read_bytes(path)

        with patch.object(trial, "tasks", rows.__getitem__), patch.object(Path, "read_bytes", changed):
            changed_bodies = dict(requests())
        self.assertEqual(changed_bodies.keys(), self.bodies.keys())
        for identity, body in changed_bodies.items():
            self.assertEqual(body, self.bodies[identity], identity)

    def test_translated_signatures(self):
        self.assertEqual(set(self.typed), {key for key, r in self.rows.items() if r["category"] != "loop"})
        for key, source in self.typed.items():
            with self.subTest(task=key):
                headers = [line for line in self.rows[key]["source"].splitlines() if line.startswith("fn ")]
                translated = [line.replace("fn ", "function ").replace(" -> ", ": ")
                              .replace(": str", ": string").replace(": bool", ": boolean") for line in headers]
                self.assertEqual([line for line in source.splitlines() if line.startswith("function ")], translated)
                self.assertEqual(calls_and_literals(source), calls_and_literals(self.rows[key]["source"]))
                self.assertNotRegex(source, r"\b(?:while|for)\b")

    def test_saved_controls(self):
        rows = [json.loads(line) for line in (HERE / "controls.jsonl").read_bytes().splitlines()]
        self.assertEqual(len(rows), 112)
        controls = {(r["arm"], r["id"]): r for r in rows}
        self.assertEqual(set(controls), {("original", k) for k in self.rows} | {("typed", k) for k in self.typed})
        for (arm, key), control in controls.items():
            with self.subTest(arm=arm, task=key):
                task = self.rows[key]
                if arm == "original":
                    self.assertEqual(control["code"], task["source"])
                else:
                    self.assertEqual(main_fields(control["code"]), main_fields(task["source"]))
                    self.assertEqual(calls_and_literals(control["code"]), calls_and_literals(self.typed[key]))
                    self.assertEqual(control["result"], controls["original", key]["result"])
                outputs = [task["expected"]] if "expected" in task else [out for _, out in task["cases"]]
                target = [[0, out + "\n"] for out in outputs]
                self.assertEqual(control["result"], dict(compiled=True, params=True, names=True, tests=True,
                                                        passed=len(outputs), disagreement=False, error=None,
                                                        native=target, wasi=target))


if __name__ == "__main__":
    unittest.main()
