"""Audit pairing and recompute results.json from records, without a model or execution."""

import argparse
from collections import Counter, defaultdict
import json
import math
import re
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import evaluate
import score
import study


def wilson(wins, total):
    z = 1.959964
    p = wins / total
    mid = p + z**2 / (2 * total)
    radius = z * math.sqrt((p * (1 - p) + z**2 / (4 * total)) / total)
    return [round(max(0.0, (mid + side * radius) / (1 + z**2 / total)), 4) for side in (-1, 1)]


def sign_test(gains, losses):
    n = gains + losses
    tail = sum(math.comb(n, i) for i in range(min(gains, losses) + 1))
    return min(1, 2 * tail / 2**n)


def validate(job, row):
    evaluate.match(job, row)
    name, _, skill, _, task, item = job
    result = row["score"]
    used = row["usage"]
    if not (used["prompt_tokens"] > 0 and
            0 <= used["completion_tokens"] <= study.PLAN["prompts"][skill]["budget"]):
        raise ValueError(f"Invalid token counts: {name}")
    if skill in ("read", "lists"):
        if result != score.reading(task, row):
            raise ValueError(f"Incorrect prediction score: {name}")
        return
    if skill == "repair":
        restored = score.restore(task, row)
        line = task["source"].splitlines()[item["line"] - 1].strip()
        exact = restored is not None and row["text"].removesuffix("\n") == line
        if result["protected"] != (restored is not None) or result["exact"] != exact:
            raise ValueError(f"Incorrect scope or restoration: {name}")
    if ("suggestion" in result) != ("corrected" in row):
        raise ValueError(f"Incomplete correction: {name}")
    if "corrected" in row:
        fence = re.fullmatch(r"```\w*\n(.*)\n```", row["text"].strip(), re.DOTALL)
        source = fence[1] if fence else row["text"]
        if skill != "write" or result["compiled"] or result["suggestion"] != score._edits(source, result["edits"]):
            raise ValueError(f"Invalid compiler copy: {name}")
    for stage in ("score", "corrected"):
        if stage not in row:
            continue
        review = row["review" if stage == "score" else "copy_review"]
        text = row["text"] if stage == "score" else result["suggestion"]
        ok = score._review(text, review)
        r = row[stage]
        n = len(task["cases"]) if skill == "write" else 1
        builds = r.get("native_build", False) and r.get("wasi_build", False)
        passed = sum(x and y for x, y in zip(r["native"], r["wasi"], strict=True)) if builds else 0
        for target in ("native", "wasi"):
            if r.get(target + "_build") and len(r[target]) != n:
                raise ValueError(f"Missing {target} inputs: {name}")
        if builds and r["disagreement"] != (r["native"] != r["wasi"]):
            raise ValueError(f"Wrong target comparison: {name}")
        if (r["compiled"], r["passed"], r["cases"]) != (builds, passed, n):
            raise ValueError(f"Inconsistent build or output counts: {name}")
        success = (ok and review["structure"] and row["finish"] == "stop"
                   and builds and passed == n and r["inline_tests"]
                   and (r["params_match"] if skill == "write" else r["protected"]))
        if r["success"] != success:
            raise ValueError(f"Inconsistent completion: {name}")


def summarize(rows, corrected=False):
    def outcome(row):
        return row.get("corrected", row["score"]) if corrected else row["score"]

    gains, losses = [], []
    families = defaultdict(lambda: [0, 0, 0])
    both = 0
    for family, a, b in rows:
        left, right = outcome(a)["success"], outcome(b)["success"]
        both += left and right
        if left != right:
            (gains if right else losses).append(a["name"].rsplit("/", 1)[0])
        group = families[family]
        group[0] += 1
        group[1] += left
        group[2] += right
    n = len(rows)
    stats = dict(tasks=n, both=both, neither=n-both-len(gains)-len(losses),
                 gains=gains, losses=losses, delta=len(gains)-len(losses),
                 paired_p=sign_test(len(gains), len(losses)),
                 families=len(families), family_n_current_var=dict(sorted(families.items())))
    if "compiled" in rows[0][1]["score"]:
        stats["build_gains"] = sum(outcome(b)["compiled"] and not outcome(a)["compiled"]
                                   for _, a, b in rows)
        stats["build_losses"] = sum(outcome(a)["compiled"] and not outcome(b)["compiled"]
                                    for _, a, b in rows)
    for index, arm in enumerate(study.ARMS, start=1):
        answers = [pair[index] for pair in rows]
        scores = [outcome(row) for row in answers]
        wins = sum(r["success"] for r in scores)
        prompt = sum(row["usage"]["prompt_tokens"] for row in answers)
        reply = sum(row["usage"]["completion_tokens"] for row in answers)
        side = dict(success=wins, wilson95=wilson(wins, n),
                    unfinished=sum(row["finish"] != "stop" for row in answers),
                    prompt=prompt, reply=reply,
                    tokens_per_success=round((prompt + reply) / wins, 1) if wins else None)
        if "compiled" in scores[0]:
            side.update(builds=sum(r["compiled"] for r in scores),
                        passed_inputs=sum(r["passed"] for r in scores),
                        inputs=sum(r["cases"] for r in scores),
                        target_disagreements=sum(r.get("disagreement", False) for r in scores),
                        failures=dict(Counter(r["error"] for r in scores if not r["success"])))
        if "exact" in scores[0]:
            side.update(exact=sum(r["exact"] for r in scores),
                        protected=sum(r["protected"] for r in scores))
        if answers[0]["name"].startswith("write/") and not corrected:
            for token in ("let mut", "var"):
                pattern = rf"(?m)^\s*{token}\s+\w+\s*="
                side[token] = sum(bool(re.search(pattern, row["text"])) for row in answers)
        if answers[0]["name"].startswith("repair/"):
            side["starts_with_fence"] = sum(r["text"].startswith("`" * 3) for r in answers)
        if corrected:
            side["compiler_copies"] = sum("corrected" in row for row in answers)
        stats[arm] = side
    return stats


def report(records):
    by_skill = defaultdict(list)
    for i, (job, row) in enumerate(zip(evaluate.jobs(), records, strict=True)):
        validate(job, row)
        if i % 2 == 0:
            first = row
        else:
            by_skill[job[2]].append((job[-1]["family"], first, row))
    result = {name: summarize(rows) for name, rows in by_skill.items()}
    # Diagnostic only. Never strip a fence to score or run a repair.
    for arm in study.ARMS:
        result["repair"][arm]["exact_line_inside_fence_only"] = sum(
            row["finish"] == "stop" and row["text"] ==
            "```blasto\n" + job[4]["source"].splitlines()[job[5]["line"] - 1].strip() + "\n```"
            for job, row in zip(evaluate.jobs(), records, strict=True)
            if job[2:4] == ("repair", arm)
        )
    result["read_single"] = summarize(by_skill["read"][:32])
    result["write_corrected"] = summarize(by_skill["write"], corrected=True)
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("records", nargs="?", type=Path, default=HERE / "records.jsonl")
    args = parser.parse_args()
    rows = [json.loads(line) for line in args.records.read_bytes().splitlines()]
    print(json.dumps(report(rows), indent=2))
