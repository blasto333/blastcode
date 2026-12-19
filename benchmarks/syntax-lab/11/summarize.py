"""Recompute paired counts from saved observations without compiling replies."""
import json
from math import comb
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from infer import completions
from study import ARMS, FAMILY, HERE, SKILLS, sha, verify


def paired(rows, predicate):
    passed = {a: {name for name, pair in rows.items() if predicate(pair[a])} for a in ARMS}
    left, right = passed.values()
    gains, losses = sorted(right - left), sorted(left - right)
    n = len(gains) + len(losses)
    tail = sum(comb(n, i) for i in range(min(len(gains), len(losses)) + 1))
    return {"pairs": len(rows), "in": len(left), "of": len(right),
            "both": len(left & right), "neither": len(rows) - len(left | right),
            "gains": gains, "losses": losses, "sign_p": min(1.0, 2 * tail / 2**n) if n else None}


def by_skill(skill, rows):
    def passed(row):
        return row["success"]

    result = {"first": paired(rows, passed)}
    for arm in ARMS:
        group = [r[arm] for r in rows.values()]
        prompt = sum(r["prompt"] for r in group)
        completion = sum(r["completion"] for r in group)
        count = result["first"][arm]
        result[arm] = dict(prompt_tokens=prompt, completion_tokens=completion,
                           tokens_per_success=round((prompt + completion) / count, 1) if count else None,
                           unfinished=[r["id"] for r in group if r["finish"] != "stop"],
                           index_eligible=sum(r["index"] is not None for r in group),
                           index_confusion=[r["id"] for r in group if r["index"]])
        if skill == "writing":
            corrected = sum(r["after"] for r in group)
            result[arm]["tokens_per_corrected_success"] = (
                round((prompt + completion) / corrected, 1) if corrected else None)
            result[arm]["compiler_copies"] = [r["id"] for r in group if "copy" in r]
        if skill == "repair":
            result[arm]["wrong_word_only"] = [r["id"] for r in group if r["word"] and not r["scope"]]
            result[arm]["protected_mismatch"] = [r["id"] for r in group if r["word"] is None]
        if skill != "reading":
            for stage in (["first", "corrected"] if skill == "writing" else ["first"]):
                runs = [r.get(stage, r.get("first", {})) for r in group]
                result[arm][stage + "_inputs_passed"] = sum(
                    x and y for run in runs if run.get("built")
                    for x, y in zip(run["native"], run["wasi"], strict=True))
                result[arm][stage + "_target_disagreements"] = sum(
                    run["native"] != run["wasi"] for run in runs if run.get("built"))
    if skill == "writing":
        result["build"] = paired(rows, lambda r: r.get("first", {}).get("built"))
        result["after_build"] = paired(rows, lambda r: r.get("corrected", r.get("first", {})).get("built"))
        result["after"] = paired(rows, lambda r: r["after"])
    if skill == "repair":
        for key in ("raw_exact", "extracted_exact", "scope"):
            result[key] = paired(rows, lambda r: r[key])
    result["families"] = dict(sorted((f, sum(FAMILY[k] == f for k in rows)) for f in set(
        FAMILY[k] for k in rows)))
    for name, flag in (("fold_count", True), ("other_families", False)):
        sample = {k: v for k, v in rows.items() if (FAMILY[k] in {"fold", "count"}) == flag}
        result[name] = paired(sample, passed)
    return result


def summarize():
    plan = verify()
    audit = json.loads((HERE / "inspection.json").read_bytes())
    path = HERE / "records.jsonl"
    if sha(path.read_bytes()) != audit["records_sha256"]:
        raise ValueError("Answers changed")
    scores = [json.loads(r) for r in (HERE / "scores.jsonl").read_text().splitlines()]
    groups = {s: {} for s in SKILLS}
    for record, row in zip(completions(path), scores, strict=True):
        if any(record[k] != row[k] for k in ("skill", "id", "arm")):
            raise ValueError("Mismatched score")
        groups[row["skill"]].setdefault(row["id"], {})[row["arm"]] = {**record, **row}
    output = {skill: by_skill(skill, group) for skill, group in groups.items()}
    for skill in SKILLS:
        output[skill]["inputs_per_arm"] = sum(len(p["expected"]) for p in plan["frozen"]["pairs"]
                                             if p["skill"] == skill)
    return output


if __name__ == "__main__":
    print(json.dumps(summarize(), indent=2))
