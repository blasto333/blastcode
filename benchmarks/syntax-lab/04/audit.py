"""Recount the local run without compiling answers or contacting a model."""
import json
from collections import Counter
from math import comb

from evaluate import unfence
from spellings import census, translate
from study import ARMS, HERE, digest, verify


def sign_test(gains, losses):
    """Two-sided exact binomial test on discordant pairs, descriptive only."""
    n = gains + losses
    tail = sum(comb(n, k) for k in range(min(gains, losses) + 1))
    return min(1.0, 2 * tail / 2**n)


def outcome(record, row, stage):
    arm, text = record["arm"], record["text"]
    stopped = record["finish"] == "stop"
    if stage == "reading":
        return dict(success=stopped and text in (row["expected"], row["expected"] + "\n"))
    code = unfence(text)
    if stage == "repair":
        expected = translate(row["source"], "short", arm)
        body = expected.removesuffix("\n")
        return dict(success=stopped and code in (body, body + "\n"),
                    raw_exact=stopped and text == expected, **spelling_counts(code, arm))
    check = record["first"]
    if stage == "compiler" and "suggestion" in check:
        code = check["suggestion"]
        check = record["corrected"]
    if check["cases"] != len(row["cases"]) or check.get("case_status_disagreement"):
        raise ValueError("investigate target or denominator discrepancy")
    success = stopped and check["compiled"] and check["passed"] == check["cases"]
    success = success and check.get("params_match") and check.get("inline_tests", True)
    if row.get("helper"):
        success = success and check.get("helper_match") and check.get("helper_reachable")
    if row.get("helper") or row.get("loop"):
        success = success and check["requirements_ok"]
    if bool(success) != check["complete"]:
        raise ValueError(f"inconsistent writing report for {record['key']}")
    return dict(success=check["complete"], builds=check["compiled"], inputs=check["cases"],
                inputs_passed=check["passed"], **spelling_counts(code, arm))


def spelling_counts(code, arm):
    counts = census(code)
    opposite = ("string", "boolean") if arm == "short" else ("str", "bool")
    return dict(mixed=counts["mixed"],
                opposite_only=not counts["mixed"] and any(counts[w] for w in opposite))


def summarize(pairs):
    result = dict(n=len(pairs), families=dict(Counter(p["family"] for p in pairs)))
    for arm in ARMS:
        rows = [p[arm] for p in pairs]
        totals = {k: sum(row[k] for row in rows) for k in rows[0]}
        cost = totals["prompt_tokens"] + totals["completion_tokens"]
        totals["tokens_per_success"] = round(cost / totals["success"], 1) if totals["success"] else None
        result[arm] = totals
    both = sum(p["short"]["success"] and p["long"]["success"] for p in pairs)
    gains = [p["key"] for p in pairs if p["long"]["success"] and not p["short"]["success"]]
    losses = [p["key"] for p in pairs if p["short"]["success"] and not p["long"]["success"]]
    result.update(both=both, neither=len(pairs)-both-len(gains)-len(losses),
                  gains=gains, losses=losses, sign_p=sign_test(len(gains), len(losses)))
    return result


def recount(records, stages):
    plan, requests = verify()
    answers = {}
    for record in records:
        identity = (record["skill"], record["key"], record["arm"])
        if identity in answers or record["request_sha256"] != digest(requests[identity][1]):
            raise ValueError(f"duplicate or mismatched record {identity}")
        if any(type(record[k]) is not int or record[k] < 0 for k in ("prompt_tokens", "completion_tokens")):
            raise ValueError("invalid usage")
        answers[identity] = record
    results = {}
    used = set()
    for stage in stages:
        skill = "writing" if stage == "compiler" else stage
        pairs = []
        for item in plan["sample"]["pairs"]:
            if item["skill"] != skill:
                continue
            key = item["key"]
            pair = dict(item)
            for arm in ARMS:
                identity = (skill, key, arm)
                used.add(identity)
                record = answers[identity]
                pair[arm] = dict(outcome(record, requests[identity][0], stage),
                                 prompt_tokens=record["prompt_tokens"],
                                 completion_tokens=record["completion_tokens"],
                                 unfinished=record["finish"] != "stop")
            pairs.append(pair)
        groups = {"all": summarize(pairs)}
        for group in ("text", "boolean", "dual"):
            groups[group] = summarize([p for p in pairs if p["group"] == group])
        if skill == "repair":
            for kind in ("text", "boolean"):
                groups["removed_" + kind] = summarize([p for p in pairs if p["repair_type"] == kind])
        results[stage] = groups
    if set(answers) != used:
        raise ValueError("unaccounted answers")
    return results


if __name__ == "__main__":
    records = [json.loads(line) for line in (HERE / "records.jsonl").read_text().splitlines()]
    print(json.dumps(recount(records, ["reading"]), indent=2))
