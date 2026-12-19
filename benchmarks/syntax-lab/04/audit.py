"""Recount the local run without compiling answers or contacting a model."""
import argparse
import json
import re
from collections import Counter
from math import comb
from pathlib import Path

from evaluate import unfence
from spellings import census, translate
from study import ARMS, HERE, PLAN, damaged, digest, verify


def sign_test(gains, losses):
    """Two-sided exact binomial test on discordant pairs, descriptive only."""
    n = gains + losses
    tail = sum(comb(n, k) for k in range(min(gains, losses) + 1))
    return min(1.0, 2 * tail / 2**n)


def outcome(record, row, stage, repair_type=None):
    arm, text = record["arm"], record["text"]
    stopped = record["finish"] == "stop"
    if stage == "reading":
        return dict(success=stopped and text in (row["expected"], row["expected"] + "\n"))
    code = unfence(text)
    if stage == "repair":
        expected = translate(row["source"], "short", arm)
        body = expected.removesuffix("\n")
        success = stopped and code in (body, body + "\n")
        # Descriptive split of failed edits. Only the byte comparison above scores.
        before, _, after = damaged(body, arm, repair_type).partition("TYPE")
        one_word = re.fullmatch(re.escape(before) + r"[A-Za-z_]\w*" + re.escape(after),
                                code.removesuffix("\n"), flags=re.ASCII)
        return dict(success=success, raw_exact=stopped and text == expected,
                    wrong_word_only=not success and bool(one_word), outside_slot=not one_word,
                    **spelling_counts(code, arm))
    check = record["first"]
    if stage == "compiler" and "suggestion" in check:
        code = check["suggestion"]
        check = record["corrected"]
    if check.get("outcomes"):
        statuses = check["outcomes"]
        if (any(len(statuses[t]) != check["cases"] for t in ("native", "wasi"))
                or sum(a and b for a, b in zip(statuses["native"], statuses["wasi"])) != check["passed"]):
            raise ValueError("inconsistent saved input outcomes")
    elif check["passed"] != (check["cases"] if check["compiled"] else 0):
        raise ValueError("missing input outcomes")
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
    counts = spelling_counts(code, arm)
    if check["compiled"] and any(counts.values()):
        raise ValueError("build accepted an opposite spelling")
    return dict(success=check["complete"], builds=check["compiled"], inputs=check["cases"],
                inputs_passed=check["passed"], **counts)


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
                pair[arm] = dict(outcome(record, requests[identity][0], stage, item.get("repair_type")),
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
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("records", type=Path, nargs="?", default=HERE / "records.jsonl")
    data = parser.parse_args().records.read_text()
    records = [json.loads(line) for line in data.splitlines()]
    result = recount(records, ["reading", "writing", "compiler", "repair"])
    result["protocol_sha256"] = digest(PLAN.read_text())
    result["records_sha256"] = digest(data)
    print(json.dumps(result, indent=2))
