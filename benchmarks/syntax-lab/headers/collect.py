"""Join the pinned controls or fresh replies in task order. Data only."""
import argparse
import json
from pathlib import Path
from runpy import run_path

HERE = Path(__file__).resolve().parent
exp = run_path(str(HERE / "experiment.py"))


def originals(root, model):
    pins = json.loads((HERE / "protocol.json").read_bytes())["controls"]
    name = "records.jsonl" if model == "qwen" else "smol-records.jsonl"
    data = (root / name).read_bytes()
    if exp["digest"](data) != pins[model]:
        raise ValueError(f"Expected {name} from {pins['commit']}")
    for item in map(json.loads, data.splitlines()):
        if (item["kind"], item["arm"]) == ("writing", "tail"):
            yield dict(pair=item["pair"], grammar=None, answer=item["answer"])


def collect(root, confirm):
    exp["check"](confirm)
    folder = HERE / "confirm" if confirm else HERE
    pins = json.loads((folder / "protocol.json").read_bytes())["pins"]["requests"]
    tasks = dict(exp["tasks"](confirm))
    for model in exp["MODELS"]:
        rows = {}
        for arm in ("free", "headers"):
            path = root / f"{model}-{arm}.jsonl"
            if not confirm and arm == "free":
                raw = originals(root, model)
            else:
                raw = map(json.loads, path.read_bytes().splitlines())
            for row in raw:
                pair = row["pair"]
                brief = tasks[pair]["task"]
                grammar = exp["digest"](exp["grammar"](brief).encode()) if arm == "headers" else None
                if (pair, arm) in rows or row["grammar"] != grammar:
                    raise ValueError(f"Duplicate or wrong grammar in {path}: {pair}")
                if row["answer"]["sha256"] != pins[model][pair][arm]:
                    raise ValueError(f"Wrong request in {path}: {pair}")
                rows[pair, arm] = row["answer"]
        if len(rows) != len(tasks) * 2:
            raise ValueError(f"Missing answers for {model}")
        for pair in tasks:
            for arm in ("free", "headers"):
                yield dict(model=model, arm=arm, pair=pair, answer=rows[pair, arm])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--confirm", action="store_true")
    args = parser.parse_args()
    combined = list(collect(args.directory, args.confirm))
    for entry in combined:
        print(json.dumps(entry, ensure_ascii=False))
