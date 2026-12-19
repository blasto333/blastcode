"""Validate the run against the frozen requests and compute paired statistics offline."""
from collections import Counter
from math import comb, sqrt
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from study import ARMS, HERE, verify


def load_lines(path):
    return [json.loads(line) for line in path.read_text().splitlines()]


def answers(path, skills):
    """Reject missing, duplicated, reordered or mispaired answers."""
    expected = [(p, arm) for p in verify()["pairs"] if p["skill"] in skills
                for arm in sorted(ARMS, key=lambda a: a != p["first"])]
    for reply, (pair, arm) in zip(load_lines(path), expected, strict=True):
        if (reply["skill"], reply["id"], reply["arm"], reply["request_sha256"]) != (
                pair["skill"], pair["id"], arm, pair["request_sha256"][arm]):
            raise ValueError(f'Unexpected answer for {pair["id"]} {arm}')
        if any(type(reply[k]) is not int or reply[k] < 0 for k in ("prompt", "completion")):
            raise ValueError("Invalid usage")
        yield pair, reply


def prediction(pair, reply):
    expected = pair["cases"][0][1]
    return {"success": reply["finish"] == "stop" and reply["text"] in (expected, expected + "\n")}


def wilson(k, n):
    z = 1.95996398454
    center = k + z*z/2
    radius = z * sqrt(k*(1-k/n) + z*z/4)
    return [round(max(0, min(1, (center + d)/(n + z*z))), 4) for d in (-radius, radius)]


def compare(outcomes):
    buckets = {"both": [], "neither": [], "gains": [], "losses": []}
    for key, result in outcomes.items():
        a, b = [result[arm]["success"] for arm in ARMS]
        category = ("both" if b else "losses") if a else ("gains" if b else "neither")
        buckets[category].append(key)
    counts = {k: len(v) for k, v in buckets.items()}
    g, l = counts["gains"], counts["losses"]
    tail = sum(comb(g+l, i) for i in range(min(g, l)+1)) / 2**(g+l)
    return dict(counts, ids=buckets, sign_p=round(min(1, 2*tail), 5))


def summarize(records):
    # Each row is (frozen pair, original reply, outcome). Corrections reuse the same tokens.
    outcomes = {}
    families = {}
    for pair, reply, outcome in records:
        key = pair["id"]
        families[key] = pair["family"]
        if reply["arm"] in outcomes.setdefault(key, {}):
            raise ValueError(f"Duplicate {key}")
        outcomes[key][reply["arm"]] = outcome
    n = len(outcomes)
    result = dict(pairs=n, families=dict(Counter(families.values())), paired=compare(outcomes))
    for subset, reserved in [("first_families", False), ("range_and_while", True)]:
        result[subset] = compare({k: v for k, v in outcomes.items()
                                  if (families[k] in ("range", "while")) == reserved})
    for arm in ARMS:
        side = [(p, r, o) for p, r, o in records if r["arm"] == arm]
        hits = sum(o["success"] for _, _, o in side)
        prompt = sum(r["prompt"] for _, r, _ in side)
        completion = sum(r["completion"] for _, r, _ in side)
        stats = dict(success=hits, wilson95=wilson(hits, n), prompt=prompt, completion=completion,
                     tokens_per_success=round((prompt+completion)/hits, 2) if hits else None,
                     unfinished=sum(r["finish"] != "stop" for _, r, _ in side))
        if side[0][0]["skill"] != "read":
            stats["inputs"] = sum(len(p["cases"]) for p, _, _ in side)
            for metric in ("compiled", "passed", "exact_update", "type_error", "overwrite",
                           "signature_error", "exact_restore", "raw_restore", "outside_span", "edited"):
                if any(metric in o for _, _, o in side):
                    stats[metric] = sum(o.get(metric, 0) for _, _, o in side)
        result[arm] = stats
    return result


def reading():
    return summarize([(p, r, prediction(p, r)) for p, r in answers(HERE / "read.jsonl", ["read"])])


if __name__ == "__main__":
    print(json.dumps(reading(), indent=2))
