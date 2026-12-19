"""Score one frozen skill. Only explicitly reviewed data may reach either compiler."""
import argparse
import json
from pathlib import Path
import re

import isolate
from plan import ARMS, HERE, HOLE, digest, encode, frozen, load_row, messages_hash, render

TARGETS = ("native", "wasi")
RAW = ("skill", "id", "variant", "messages_sha256", "finish", "text", "usage")
LITERALS = re.compile(r'"(?:\\.|[^"\\\n])*"|//[^\n]*')


def code_only(text):
    return LITERALS.sub(" ", text)


def parens(source):
    pairs = depth = 0
    for char in code_only(source):
        if char == "(":
            depth += 1
        if char == ")" and depth:
            pairs += 1
            depth -= 1
    return pairs


def within_hole(text):
    """A conservative prefilter, followed by actual parsing in the intact context."""
    # Prevent an early close, sibling print argument, statement, declaration,
    # or a comment swallowing any of the protected suffix.
    if not text or any(m[0].startswith("//") for m in LITERALS.finditer(text)):
        return False
    code = code_only(text)
    if re.search(r'[";`@#]|\b(?:fn|let|test|record|print|while|for|fail)\b', code):
        return False
    stack = []
    for ch in code:
        if ch in "([{":
            stack.append(ch)
        elif ch in ")]}":
            if not stack or stack.pop() != "([{"[")]}".index(ch)]:
                return False
        elif ch == "," and not stack:
            return False
    return not stack


def signatures(doc, row):
    """The declared types and order must match even when all outputs agree."""
    actual = {f["name"]: f["signature"] for f in doc["functions"]}
    for name in ["main"] + ([row["helper"]] if row.get("helper") else []):
        expected = re.search(r"fn " + re.escape(name) + r"\([^)]*\)[^{]*", row["source"])[0]
        sig = actual.get(name, "")
        if "!pure" not in expected:
            sig = sig.removesuffix(" !pure")
        if re.sub(r"\s+", "", sig) != re.sub(r"\s+", "", expected):
            return False
    return True


def batch(path, skill):
    plan, requests = frozen()
    cases = {case["id"]: case for case in plan["cases"]}
    selected = [req for req in requests if req["skill"] == skill]
    answers = []
    for line in path.read_bytes().splitlines(keepends=True):
        if not line.endswith(b"\n"):
            raise ValueError("Unfinished record")
        item = json.loads(line)
        if item["skill"] == skill:
            answers.append({key: item[key] for key in RAW})
    for req, reply in zip(selected, answers, strict=True):
        if any(req[k] != reply[k] for k in ("id", "variant", "skill")) or (
                reply["messages_sha256"] != messages_hash(req)):
            raise ValueError("Different or reordered request")
    return cases, answers


def read_score(record, case):
    expected = case["expected"][0][1]
    reason = "" if record["text"] in (expected, expected + "\n") else "output"
    if record["finish"] != "stop":
        reason = "unfinished"
    source, _ = render(case, record["variant"])
    return dict(success=not reason, reason=reason, paren_pairs=parens(source))


def code_score(record, case, review, compilers):
    arm = record["variant"]
    repair = record["skill"] == "repair"
    code = record["text"].strip()
    key = record["id"] + ":" + arm
    stats = dict(build=False, success=False, passed=0, total=len(case["expected"]),
                 paren_pairs=parens(code), reason="unfinished")
    if repair:
        before, region = render(case, arm)
        stats.update(exact=record["finish"] == "stop" and code == region, protected=False)
    if not code or record["finish"] != "stop":
        return stats
    if key in review["skip"]:
        return dict(stats, reason=review["skip"][key])
    if repair:
        if not within_hole(code):
            return dict(stats, reason="outside expression")
        prefix, suffix = before.split(region)
        if digest(prefix + HOLE + suffix) != case["broken_sha256"]:
            raise ValueError("Changed protected source")
        program = prefix + code + suffix
        stats["protected"] = True
    else:
        program = code
    stats["program_sha256"] = digest(program)
    report = isolate.evaluate(compilers[ARMS.index(arm)], program,
                              [args for args, _ in case["expected"]], reviewed=True)
    if report["check"]["code"]:
        check = report["check"]
        try:
            failure = json.loads(check["out"])
            return dict(stats, reason=failure["code"], diagnostic=failure["message"])
        except (ValueError, KeyError, TypeError):
            return dict(stats, reason="check failed", check_code=check["code"],
                        diagnostic=check["err"][:300])
    stats["build"] = all(report[t]["code"] == 0 for t in TARGETS)
    if not stats["build"]:
        return dict(stats, reason="build", build_codes=[report[t]["code"] for t in TARGETS])
    try:
        stats["signature"] = not report["doc"]["code"] and signatures(
            json.loads(report["doc"]["out"]), load_row(case))
    except (ValueError, KeyError, TypeError):
        stats["signature"] = False
    if report["doc"]["code"]:
        stats["doc_code"] = report["doc"]["code"]
    stats["tests"] = {t: report["test_" + t]["code"] for t in TARGETS if "test_" + t in report}
    stats["runs"] = {t: [[run["code"], run["out"]] for run in report[t]["runs"]] for t in TARGETS}
    for native, wasi, (_, expected) in zip(*stats["runs"].values(), case["expected"], strict=True):
        stats["passed"] += native == wasi == [0, expected + "\n"]
    # Manual data-flow review is needed for actual choice, nesting and helper
    # use. Comparing the signature alone cannot distinguish an unused helper.
    reason = review["structure"].get(key, "")
    if not reason and not stats["signature"]:
        reason = "signature"
    if not reason and stats["tests"]:
        reason = "added tests"
    if not reason and stats["passed"] != stats["total"]:
        reason = "behavior"
    return dict(stats, success=not reason, reason=reason)


def score(path, skill, compilers, reviewed):
    cases, answers = batch(path, skill)
    if skill != "read":
        if not reviewed or not compilers:
            raise ValueError("Review every code reply first and supply both compilers")
        review = json.loads((HERE / "inspection.json").read_bytes())[skill]
        keys = {r["id"] + ":" + r["variant"] for r in answers}
        if not (review["skip"].keys() | review["structure"].keys()) <= keys:
            raise ValueError("Unknown inspection key")
        if digest(encode(answers)) != review["sha256"]:
            raise ValueError("Answers do not match the inspected batch")
    for record in answers:
        case = cases[record["id"]]
        result = (read_score(record, case) if skill == "read"
                  else code_score(record, case, review, compilers))
        yield dict(record, family=case["family"], **result)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("skill", choices=["read", "write", "repair"])
    parser.add_argument("records", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--compilers", nargs=2, type=Path)
    parser.add_argument("--reviewed", action="store_true", help="I inspected the complete batch")
    args = parser.parse_args()
    with args.out.open("x", encoding="utf-8") as log:
        for record in score(args.records, args.skill, args.compilers, args.reviewed):
            print(encode(record).decode(), file=log, flush=True)
