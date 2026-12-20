"""Rebuild the handwritten references on native Linux and WASI before scoring."""
import argparse
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "compact")]
import extra_cases
import replay
import runner_sandbox


def check(command, example):
    source = example["source"]
    task = example if "cases" in example else {"cases": [[example["args"], example["expected"]]]}
    observed, _ = replay.run(command, task, source, "verify")
    if not (observed["compiled"] and observed["tests"] and observed["params"] and observed["names"]
            and observed["passed"] == len(task["cases"])
            and not observed["disagreement"]):
        raise ValueError(f"Reference failed: {example['id']}: {observed}")
    return dict(id=example["id"], source=replay.infer.digest(source.encode()),
                native=observed["native"], wasi=observed["wasi"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", required=True, type=Path)
    parser.add_argument("--docker", action="store_true", help="Use the GitHub runner sandbox")
    parser.add_argument("--seed", type=int, default=0, help="Regenerate five inputs per writing task only")
    opts = parser.parse_args()
    command = (runner_sandbox if opts.docker else replay).sandbox(opts.blasto)
    for name in (("write.json",) if opts.seed else ("read.json", "write.json")):
        items = json.loads((HERE / name).read_bytes())
        if opts.seed:
            items = extra_cases.expand(items, opts.seed)
        for item in items:
            print(json.dumps(check(command, item)), flush=True)
