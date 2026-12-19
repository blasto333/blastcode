"""Check the reviewed writing references offline on native and WASI."""
import argparse
from collections import Counter
from pathlib import Path
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import verify_data


def check_tasks(tasks):
    groups = ("formatting", "conditions", "loops", "helpers")
    if Counter(t["group"] for t in tasks) != dict.fromkeys(groups, 8):
        raise ValueError("Expected eight tasks per group")

    sources = set()
    prompts = set()
    for file in ("train.json", "read-train.json", "text-train.json"):
        for row in verify_data.rows(file):
            sources.add(row["source"].strip())
            prompts.add(row["task"].strip())

    for task in tasks:
        name = task["id"]
        source = task["source"].strip()
        prompt = task["task"].strip()
        if not source or not prompt or source in sources or prompt in prompts:
            raise ValueError(f"{name}: missing or reused source or prompt")
        sources.add(source)
        prompts.add(prompt)
        if bool(task.get("helper")) != (task["group"] == "helpers"):
            raise ValueError(f"{name}: unexpected or missing helper name")
        if task.get("loop", False) is not (task["group"] == "loops"):
            raise ValueError(f"{name}: unexpected or missing loop requirement")
        cases = task["cases"]
        if len(cases) != 5 or len({tuple(args) for args, _ in cases}) != 5:
            raise ValueError(f"{name}: expected five distinct inputs")
        for args, expected in cases:
            if len(args) != len(task["params"]) or not all(isinstance(s, str) for s in [*args, expected]):
                raise ValueError(f"{name}: invalid case")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", required=True, type=Path)
    cli = parser.parse_args().blasto.resolve()
    tasks = verify_data.rows(HERE / "tasks.json")
    check_tasks(tasks)
    count = 0
    for task in tasks:
        with tempfile.TemporaryDirectory() as work:
            count += verify_data.verify(cli, task, Path(work))
    print(f"{len(tasks)} programs, {count} cases passed on each target (native and WASI)")
