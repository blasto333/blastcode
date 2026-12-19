"""Check independent tasks and their separation from known training data offline."""
import json
from pathlib import Path
from runpy import run_path

HERE = Path(__file__).resolve().parent
exp = run_path(str(HERE / "experiment.py"))
bench = exp["BENCH"]


def validate():
    train = sorted(bench.glob("*train.json")) + sorted((bench / "training-v2").glob("*/*.json"))
    prior = sorted(bench.glob("*writing.json")) + [bench / "fresh-writing-v2/tasks.json"]
    sources, prompts = set(), set()
    for path in train + prior:
        for task in json.loads(path.read_bytes()):
            if "source" in task:
                sources.add(task["source"].strip())
            if "task" in task:
                prompts.add(task["task"].strip())
    for key, task in exp["tasks"](True):
        brief, source = task["task"].strip(), task["source"].strip()
        if not source or source in sources or not brief or brief in prompts:
            raise ValueError(f"Blank or repeated task or source: {key}")
        sources.add(source)
        prompts.add(brief)
        main, helper = exp["headers"](brief)
        if not (main + " {" in source and helper + " {" in source
                and helper.startswith("fn " + task["helper"] + "(")):
            raise ValueError(f"Check reference declarations: {key}")
        if len(task["cases"]) != 5 or len({tuple(x) for x, _ in task["cases"]}) != 5:
            raise ValueError(f"Five distinct inputs needed: {key}")
        for args, expected in task["cases"]:
            if len(args) != len(task["params"]) or not all(isinstance(x, str) for x in [*args, expected]):
                raise ValueError(f"Check test inputs: {key}")
    return len(train), len(prior)


if __name__ == "__main__":
    print("No exact duplicates in training and earlier writing files:", validate())
