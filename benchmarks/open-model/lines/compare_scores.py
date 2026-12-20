"""Compare two reviewed score artifacts offline. Never load a model or execute a reply."""
import argparse
import json
from pathlib import Path
import re
import stat
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import paired
from paired import bench
from validate_pair import inventory, read

require = bench.require
IDENTITY = {"model", "arm", "id", "repeat"}
RESULT = {"compiled", "params", "names", "tests", "passed", "disagreement", "error"}


def load(path, digest=None):
    raw = read(path, 32_000_000 if path.name == "observations.json" else 16_000_000)
    if digest is not None:
        require(bench.infer.digest(raw) == digest, "score file differs from its recorded digest")
    return json.loads(raw, object_pairs_hook=bench.report.unique)


def same(actual, expected):
    # A JSON true must not pass as a count of one.
    return json.dumps(actual, sort_keys=True, allow_nan=False) == json.dumps(expected, sort_keys=True)


def check_result(result, expected, rejection=None):
    fields = RESULT | ({"native", "wasi"} if result["compiled"] else set())
    require(result.keys() == fields, "observation fields")
    if rejection:
        require(same(result, bench.replay.rejected(rejection)), "rejected answer")
        return False
    require(result["error"] != "unfinished", "unexpected unfinished answer")
    return bench.report.check_status(result, expected)


def check_attempts(pairs, runs, edits):
    """Match each observation to exactly one reply, in the scorer's original order."""
    writing = ((row, task) for row, task in pairs if row["skill"] == "write")
    scores = {}
    changed = 0
    for (row, task), run in zip(writing, runs, strict=True):
        identity = {k: row[k] for k in IDENTITY}
        require(run.keys() == IDENTITY | {"first", "after"} and
                same({k: run[k] for k in IDENTITY}, identity), "writing observation order")
        expected = [want for _, want in task["cases"]]
        source = bench.replay.source(row["text"])
        rejection = None
        if row["finish"] != "stop":
            rejection = "unfinished"
        elif len(source.encode()) > 8192:
            rejection = "size"
        first = check_result(run["first"], expected, rejection)
        after = first
        if run["after"] is not None:
            require(run["first"]["error"] in ("parse", "compile") and changed < len(edits),
                    "unexpected compiler edit")
            edit = edits[changed]
            code = edit["code"]
            require(same(edit, dict(**identity, code=code)) and isinstance(code, str) and
                    code.strip() and code != source and len(code.encode()) <= 8192, "edited source")
            after = check_result(run["after"], expected)
            changed += 1
        scores.setdefault(row["arm"], {})[row["id"]] = (first, after)
    require(changed == len(edits), "suggestions still awaiting review or execution")
    return scores


def verify(folder, journal, variant, validate):
    require(stat.S_ISDIR(folder.lstat().st_mode), "expected a score directory")
    names = {"source.json", "observations.json"}
    names.update(p.name for p in folder.iterdir() if p.name in ("suggestions.json", "summary.json"))
    inventory(folder, names)
    meta = load(folder / "source.json")
    fields = {"run_id", "source", "model", "reviewed", "observations", "edits"}
    if "summary.json" not in names and "seed" in meta:
        fields.add("seed")
    require(meta.keys() == fields and
            re.fullmatch(r"[1-9][0-9]{0,18}", meta["run_id"]) and meta["source"] == variant and
            meta["model"] == paired.MODEL and
            all(isinstance(meta[k], str) and re.fullmatch("[0-9a-f]{64}", meta[k])
                for k in ("reviewed", "observations")), "wrong score source")
    data = load(journal, meta["reviewed"])
    require(data.keys() == {"model_id", "label", "config", "rows"} and
            data["config"] == paired.CONFIG and data["label"] == paired.MODEL, "wrong trial")
    for row in data["rows"]:
        budget = bench.LIMITS[paired.CONFIG["budget"]][int(row["skill"] == "write")]
        require(row.keys() == IDENTITY | {"skill", "request", "text", "finish", "elapsed_ms",
                                          "prompt_tokens", "completion_tokens"} and
                row["finish"] in ("stop", "length") and type(row["repeat"]) is int and
                0 < row["prompt_tokens"] <= 4096 - budget and row["completion_tokens"] <= budget,
                "local response")
    summary = load(folder / "summary.json") if "summary.json" in names else None
    seed = summary.get("seed", "0") if summary is not None else meta.get("seed", "0")
    pairs = validate(data, seed)
    runs = load(folder / "observations.json", meta["observations"])
    require(isinstance(runs, list), "observations")
    if "suggestions.json" in names:
        require(isinstance(meta["edits"], str) and re.fullmatch("[0-9a-f]{64}", meta["edits"]),
                "suggestions still awaiting review")
        edits = load(folder / "suggestions.json", meta["edits"])
        require(isinstance(edits, list) and edits, "suggestions")
    else:
        require(meta["edits"] == "", "missing edited copies")
        edits = []
    hits = check_attempts(pairs, runs, edits)
    metrics = bench.metrics.summarize([r for r, _ in pairs], runs)
    commit = None
    if "summary.json" in names:
        commit = summary["commit"]
        require(re.fullmatch("[0-9a-f]{40}", commit) and
                same(summary, dict(summary=metrics, config=paired.CONFIG, label=paired.MODEL,
                                   model_id=paired.MODEL, commit=commit,
                                   **({"seed": seed} if seed != "0" else {}))), "score summary")
    return (meta["run_id"], commit, seed), pairs, hits, metrics["write"]


def compare(comparison, base, adapter):
    require(paired.fingerprint() == paired.study.load("pair-design.json"), "changed comparison")

    def validate(data, seed):
        return bench.scoring_inputs(bench.validated(data), "lines", seed)

    return compare_validated(comparison, base, adapter, validate)


def compare_validated(comparison, base, adapter, validate):
    inventory(comparison, ["base.json", "adapter.json", "summary.json"])
    origin, old, before, original = verify(base, comparison / "base.json", "base", validate)
    other, new, after, adapted = verify(adapter, comparison / "adapter.json", "adapter", validate)
    require(origin == other, "different source runs, commits or seeds")
    summary = load(comparison / "summary.json")
    digest = summary["adapter_sha256"]
    counts = paired.counts_for(old, new)
    require(re.fullmatch("[0-9a-f]{64}", digest) and
            same(summary, dict(adapter_sha256=digest, comparisons=counts)), "comparison summary")
    reading, writing = {}, {}
    for arm in before:
        reading[arm] = counts["read-" + arm]
        row = writing[arm] = dict(questions=len(before[arm]), base=original[arm], adapter=adapted[arm])
        for i, stage in enumerate(("first", "after")):
            left = {k for k, scores in before[arm].items() if scores[i]}
            right = {k for k, scores in after[arm].items() if scores[i]}
            row[stage] = dict(base=len(left), adapter=len(right),
                              gained=len(right - left), lost=len(left - right))
    return dict(run_id=origin[0], seed=origin[2], adapter_sha256=digest, reading=reading, writing=writing,
                note="Gained and lost compare the adapter with the base on the same tasks. "
                     "After includes unchanged replies. Check required helper calls and loops manually.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("comparison", "base", "adapter"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    try:
        print(json.dumps(compare(args.comparison, args.base, args.adapter), indent=2))
    except (OSError, KeyError, TypeError, AttributeError, RecursionError, ValueError) as error:
        parser.error(str(error) if isinstance(error, ValueError) else "Missing or invalid score data")
