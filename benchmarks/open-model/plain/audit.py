"""Check saved observations and compute scores without calling a model or executing answers."""
import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import prepare
import stats
import trial


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def checked(row, expected):
    for key in ("compiled", "names", "params", "tests", "disagreement"):
        require(type(row[key]) is bool, key)
    require(type(row["passed"]) is int, "case count")
    if not row["compiled"]:
        require(row["error"] in ("parse", "compile", "dialect", "unfinished")
                and not any(row[k] for k in ("names", "params", "tests", "disagreement", "passed"))
                and "native" not in row and "wasi" not in row, "invalid rejection")
        return
    require(row["error"] is None, "compiled with error")
    for target in ("native", "wasi"):
        require(len(row[target]) == 5 and all(type(status) is int and isinstance(out, str)
                for status, out in row[target]), "invalid outputs")
    pairs = zip(row["native"], row["wasi"], expected, strict=True)
    require(row["passed"] == sum(a == b == [0, val + "\n"] for a, b, val in pairs)
            and row["disagreement"] == (row["native"] != row["wasi"]), "incorrect case counts")


def validate(records, sources, edits, runs, group, *, translations=False):
    prepare.valid(records)
    adapter = group == "adapter"
    model = "qwen15" if adapter else group
    expected = [(model, arm, skill, key) for arm, skill, key, _ in trial.cells(model, adapter)]
    require([(r["model"], r["arm"], r["skill"], r["id"]) for r in records] == expected,
            "missing, unexpected or reordered requests")
    if translations:
        require(prepare.prepare(records) == sources, "prepared sources or translations differ")
    answers = {t["id"]: t["expected"] for t in trial.tasks("read")}
    for row in records:
        if row["skill"] == "read":
            answer = answers[row["id"]]
            row["correct"] = row["finish"] == "stop" and row["text"] in (answer, answer + "\n")
    cases = {t["id"]: [val for args, val in t["cases"]] for t in trial.tasks("write")}
    proposed = []
    writes = [r for r in records if r["skill"] == "write"]
    for row, source, run in zip(writes, sources, runs, strict=True):
        require(prepare.key(row) == prepare.key(source) == prepare.key(run), "mismatched observation")
        require(trial.digest(row["text"].encode()) == source["sha256"] == run["sha256"], "wrong reply")
        typed = row["arm"] == "typed"
        first, after = run["first"], run["after"]
        if row["finish"] != "stop":
            require(source["code"] is None and source["error"] == "unfinished", "truncated reply")
        elif typed:
            require((source["error"] == "dialect" and source["code"] is None)
                    or (source["error"] is None and isinstance(source["code"], str)
                        and source["code"].startswith("fn ")), "invalid translation")
        else:
            require(source["error"] is None and source["code"] == prepare.source(row["text"]),
                    "changed Blasto answer")
        require(source["error"] == (first["error"] if first["error"] in ("unfinished", "dialect")
                                    else None), "changed rejection")
        checked(first, cases[row["id"]])
        if after is not None:
            require(not typed and first["error"] in ("parse", "compile") and after["code"]
                    and after["error"] in (None, "parse", "compile"), "unexpected correction")
            proposed.append(dict(**prepare.identity(row), code=after["code"]))
            checked(after, cases[row["id"]])
    require(proposed == edits, "mismatched corrections")


def audit(folder, *, translations=False):
    trial.verify()
    records, runs = [], []
    groups = json.loads((folder / "reviewed.json").read_bytes(), object_pairs_hook=prepare.unique)
    require(bool(groups), "empty review manifest")
    models = set((*trial.MODELS, "adapter"))
    require(groups.keys() <= models, "unknown model")
    labels = ("records", "sources", "edits", "runs")
    expected = {folder / f"{name}.{label}.jsonl" for name in groups for label in labels}
    require(set(folder.rglob("*.jsonl")) == expected, "missing or unexpected evidence files")
    for name, hashes in groups.items():
        require(set(hashes) == set(labels), "missing or unexpected evidence hashes")
        files = []
        for label in labels:
            data = (folder / (name + "." + label + ".jsonl")).read_bytes()
            require(trial.digest(data) == hashes[label], f"changed {name} {label}")
            files.append(prepare.decode(data))
        validate(*files, name, translations=translations)
        records.extend(files[0])
        runs.extend(files[3])
    missing = sorted(models - groups.keys())
    return dict(pending=missing, **stats.summarize(records, runs))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--translations", action="store_true",
                        help="Use Node.js and TypeScript 5.9.3 to reproduce saved translations and rejections")
    args = parser.parse_args()
    print(json.dumps(audit(HERE / "evidence", translations=args.translations), indent=2))
