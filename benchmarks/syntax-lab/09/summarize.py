"""Rebuild paired results from scored records. Performs no inference or execution."""

import argparse
import json
from collections import Counter, defaultdict
from math import comb, sqrt
from pathlib import Path

ARMS = ("if", "ternary")
METRICS = {
    "read": ("success",),
    "write": ("success", "build"),
    "repair": ("success", "build", "exact"),
}


def wilson(k, n):
    z = 1.959963984540054
    center = k + z * z / 2
    margin = z * sqrt(k * (1 - k / n) + z * z / 4)
    return [round((center + sign * margin) / (n + z * z), 5) for sign in (-1, 1)]


def paired(pairs, metric):
    gains, losses = [], []
    both = 0
    for a, b in pairs:
        if a[metric] != b[metric]:
            (gains if b[metric] else losses).append(a["id"])
        elif a[metric]:
            both += 1
    g, l = len(gains), len(losses)
    # Exact two-sided binomial test conditional on discordances. No discordances => p = 1.
    tail = sum(comb(g + l, k) for k in range(min(g, l) + 1))
    return {
        "both": both, "neither": len(pairs) - both - g - l,
        "gains": g, "losses": l, "net": g - l,
        "gain_ids": sorted(gains), "loss_ids": sorted(losses),
        "sign_p": min(1.0, 2 * tail / 2 ** (g + l)),
    }


def cost(rows, successes):
    usage = [r["usage"] for r in rows if r["usage"] is not None]
    totals = {}
    for name in ("prompt", "completion"):
        counts = [u[name + "_tokens"] for u in usage]
        if any(type(x) is not int or x < 0 for x in counts):
            raise ValueError("Expected nonnegative token counts")
        totals[name] = sum(counts)
    totals["combined"] = totals["prompt"] + totals["completion"]
    complete = len(usage) == len(rows)
    return {
        "known_attempts": len(usage),
        "known_totals": totals,
        "totals": totals if complete else None,
        "per_success": ({k: round(v / successes, 2) for k, v in totals.items()}
                        if complete and successes else None),
    }


def arm(rows, metrics):
    counts = {m: sum(r[m] for r in rows) for m in metrics}
    return {
        "attempts": len(rows), **counts,
        "wilson95": {m: wilson(k, len(rows)) for m, k in counts.items()},
        "failures": dict(Counter(r["reason"] for r in rows if not r["success"])),
        "finish": dict(Counter(str(r["finish"]) for r in rows)),
        "paren_pairs": sum(r["paren_pairs"] for r in rows),
        "tokens": cost(rows, counts["success"]),
    }


def skill_summary(pairs, metrics):
    families = defaultdict(list)
    for a, b in pairs:
        families[a["family"]].append((a, b))
    effects = {}
    for family, group in sorted(families.items()):
        p = paired(group, "success")
        effects[family] = {
            "n": len(group), "if": p["both"] + p["losses"],
            "ternary": p["both"] + p["gains"],
            "gains": p["gains"], "losses": p["losses"],
        }
    common = [(a, b) for a, b in pairs if a["success"] and b["success"]]
    return {
        "n": len(pairs),
        "arms": {v: arm(rows, metrics) for v, rows in zip(ARMS, zip(*pairs))},
        "paired": {m: paired(pairs, m) for m in metrics},
        "paren_pairs_on_joint_successes": {
            v: sum(pair[i]["paren_pairs"] for pair in common) for i, v in enumerate(ARMS)
        },
        "families": effects,
    }


def summarize(records):
    by_id = defaultdict(dict)
    for r in records:
        skill, variant = r["skill"], r["variant"]
        key = skill, r["id"]
        if skill not in METRICS or variant not in ARMS or variant in by_id[key]:
            raise ValueError(f"Unknown condition or duplicate {key} {variant}")
        if any(type(r[m]) is not bool for m in METRICS[skill]):
            raise ValueError(f"Missing boolean score for {key} {variant}")
        if type(r["paren_pairs"]) is not int or r["paren_pairs"] < 0:
            raise ValueError(f"Invalid parentheses count for {key} {variant}")
        by_id[key][variant] = r

    groups = defaultdict(list)
    for key, variants in sorted(by_id.items()):
        if variants.keys() != set(ARMS):
            raise ValueError(f"Incomplete pair {key}")
        a, b = (variants[v] for v in ARMS)
        if a["family"] != b["family"]:
            raise ValueError(f"Different families in pair {key}")
        groups[key[0]].append((a, b))
    if not groups:
        raise ValueError("No scored records")

    return {
        "compiler_only_edits_attempted": 0,
        "interpretation": [
            "Gains favor ternary. Family counts refer to successful answers.",
            "Wilson 95% intervals and two-sided exact sign tests treat tasks as independent. "
            "Related public tasks limit that assumption. Values are descriptive.",
            "Token costs include failed attempts. Null costs indicate missing usage or no successes.",
            "Parentheses count lexical pairs, including calls. Joint counts restrict both arms to the same successes.",
        ],
        "skills": {s: skill_summary(groups[s], metrics)
                   for s, metrics in METRICS.items() if s in groups},
    }


if __name__ == "__main__":
    here = Path(__file__).resolve().parent
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("records", nargs="?", type=Path, default=here / "records.jsonl")
    parser.add_argument("results", nargs="?", type=Path, default=here / "results.json")
    args = parser.parse_args()
    with args.records.open(encoding="utf-8") as stream:
        result = summarize(json.loads(line) for line in stream)
    args.results.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
