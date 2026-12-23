"""Compare first answers on both print compilers without running any code."""
import argparse
import json
from pathlib import Path

from archive_prompts import archived_bytes
from generate import INSTRUCTION
from paired_summary import TOKENS, check_writing, compare, require, sha

HERE = Path(__file__).resolve().parent
GUIDES = {"public": "print-public.txt", "text": "text.txt", "lines": "text-v2.txt"}


def summarize(root, guide, version, models):
    source = (HERE / "print-writing.json").read_bytes()
    tasks = json.loads(source)
    path = root / f"{guide}-{version}.json"
    scores = json.loads(path.read_bytes())
    directory = root / f"run-{guide}"
    context = archived_bytes(HERE / "contexts" / GUIDES[guide])
    require((directory / "llms.txt").read_bytes() == context, directory)
    ids = {task["id"] for task in tasks}
    require(len(ids) == len(tasks) and ids == {p.stem for p in directory.glob("*.json")}, directory)
    for task, row in zip(tasks, scores, strict=True):
        file = directory / (task["id"] + ".json")
        reply = json.loads(file.read_bytes())
        models.add(reply["model"])
        require(task["id"] == row["id"] == reply["id"] and "compiler_edits" not in reply, file)
        require(reply["context_sha256"] == sha(context) and reply["suite_sha256"] == sha(source), file)
        require(reply["prompt_sha256"] == sha((INSTRUCTION + task["task"]).encode()), file)
        require(all(type(row[k]) is int and row[k] >= 0 and reply["usage"][k] == row[k] for k in TOKENS), file)
        check_writing(row, task, reply, path)
    totals = ("compiled", "cases", "passed", "success", "signature_pass", "checked_pass", *TOKENS)
    return dict(suite_sha256=sha(source), context_sha256=sha(context), total=len(tasks),
                **{k: sum(r[k] for r in scores) for k in totals},
                correct_ids=[r["id"] for r in scores if r["checked_pass"]],
                compiled_ids=[r["id"] for r in scores if r["compiled"]],
                target_disagreements=[r["id"] for r in scores if r.get("case_status_disagreement")])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    root = parser.parse_args().root
    models = set()
    runs = {f"{guide}-{version}": summarize(root, guide, version, models)
            for guide in GUIDES for version in ("before", "after")}
    require(len(models) == 1, root)
    pairs = [(f"{g}-before", f"{g}-after") for g in GUIDES]
    pairs.extend([("public-after", "lines-after"), ("text-after", "lines-after")])
    changes = {f"{a} to {b}": compare(runs[a], runs[b]) for a, b in pairs}
    print(json.dumps(dict(model=models.pop(), runs=runs, changes=changes), indent=2))


if __name__ == "__main__":
    main()
