"""Reconstruct requests and re-score text. Never run a model or a saved program."""

import argparse
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import re
from runpy import run_path

HERE = Path(__file__).resolve().parent
FIXTURES = HERE.parents[1] / "open-model"
rows = run_path(str(HERE / "prompts.py"))["rows"]
DIGESTS = {
    "records.jsonl": "95259db89e6f3363c201d41914d6725b3046f5124d5505ba3c38dc9fa38e7fd2",
    "smol-records.jsonl": "7afbe7b518433e7b2b5d64a121a4eeae08913677364f698b1fda959c8db435c2",
}
MODELS = {
    "records.jsonl": "qwen2.5-coder-1.5b-instruct",
    "smol-records.jsonl": "smollm2-1.7b-instruct",
}


def request(row, model):
    """Reproduce the request bytes sent to llama.cpp, including key order."""
    messages = [{"role": "user", "content": row["user"]}]
    if "system" in row:
        messages.insert(0, {"role": "system", "content": row["system"]})
    cap = 64 if row["kind"] == "reading" else 384
    return json.dumps(dict(model=model, temperature=0, seed=42, max_tokens=cap,
                           messages=messages)).encode()


def require(condition, message):
    if not condition:
        raise ValueError(message)


def repair(text, expected, finished):
    # No trimming of spaces, indentation or extra blank lines.
    wrapped = re.fullmatch(r"```\w*\n(.*\n)```\n?", text, re.DOTALL)
    code = wrapped[1] if wrapped else text
    return dict(raw_exact=finished and text == expected,
                code_exact=finished and code == expected,
                passed=finished and code.removesuffix("\n") == expected.removesuffix("\n"))


def writing(record, index, finished):
    """Validate the stored execution and human decision. Do not execute the answer."""
    score = record["score"]
    key = record["pair"]
    require(score["pair"] == key and score["arm"] == record["arm"]
            and score["idx"] == index and key.rsplit("-", 1)[1] == score["id"], key)
    require(score["cases"] == 5 and type(score["passed"]) is int
            and 0 <= score["passed"] <= 5, key)
    if score["compiled"] is True:
        require(score["case_status_disagreement"] is False and "error" not in score, key)
        checked = (score["passed"] == 5 and score["params_match"] is True
                   and score["declares_helper"] is True and score.get("inline_tests", True) is True)
    else:
        require(score["compiled"] is False and score["passed"] == 0 and score["error"], key)
        checked = False
    require(type(record["reviewed_helper"]) is bool, key)
    complete = checked and finished and record["reviewed_helper"]
    require(score["complete"] is complete, key)
    return complete


def audit(data, model):
    counts, winners = {}, {}
    for i, (row, saved) in enumerate(zip(rows(FIXTURES), data, strict=True)):
        key = row["pair"]
        require(all(saved[k] == v for k, v in row.items()), key)
        require(("system" in saved) == ("system" in row), key)
        kind, arm = row["kind"], row["arm"]
        answer = saved["answer"]
        require(sha256(request(row, model)).hexdigest() == answer["sha256"], key)
        usage = answer["usage"]
        require(usage["total_tokens"] == usage["prompt_tokens"] + usage["completion_tokens"], key)
        require(all(type(v) is int and v >= 0 for v in usage.values()), key)
        require(answer["finish"] in ("stop", "length"), key)
        finished = answer["finish"] == "stop"
        tally = counts.setdefault((kind, arm), Counter())
        tally.update(usage)
        tally.update(attempts=1, unfinished=int(not finished))
        if kind == "reading":
            passed = finished and answer["text"] in (row["expected"], row["expected"] + "\n")
        elif kind == "writing":
            passed = writing(saved, i, finished)
            score = saved["score"]
            has_arrow = re.search(r"fn\s+main\s*\([^)]*\)\s*->", answer["text"])
            tally.update(main_with_arrow=int(bool(has_arrow)), built=int(score["compiled"]),
                         inputs_passed=score["passed"],
                         types_matched=int(score.get("params_match", False)))
        else:
            match = repair(answer["text"], row["expected"], finished)
            require(all(saved[k] is v for k, v in match.items()), key)
            tally.update(raw_exact=int(match["raw_exact"]), code_exact=int(match["code_exact"]))
            passed = match["passed"]
        require(saved["passed"] is passed, key)
        # The first archive stored the relaxed repair measure under "passed".
        # Report strict raw outcomes first, including for paired changes.
        if kind == "repair":
            tally["optional_newline"] += int(passed)
            passed = match["raw_exact"]
        tally["passed"] += int(passed)
        wins = winners.setdefault((kind, arm), set())
        if passed:
            wins.add(key)
    result = {}
    for kind in ("reading", "writing", "repair"):
        old, new = [winners[kind, arm] for arm in ("tail", "return")]
        result[kind] = {arm: dict(counts[kind, arm]) for arm in ("tail", "return")}
        for arm in ("tail", "return"):
            stats = result[kind][arm]
            stats["tokens_per_success"] = (
                round(stats["total_tokens"] / stats["passed"], 2) if stats["passed"] else None
            )
        result[kind].update(gained=sorted(new - old), lost=sorted(old - new))
    return result


def summary():
    reports = {}
    for filename, model in MODELS.items():
        archive = (HERE / filename).read_bytes()
        require(sha256(archive).hexdigest() == DIGESTS[filename], filename)
        reports[model] = audit(map(json.loads, archive.splitlines()), model)
    return reports


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--requests", choices=list(MODELS.values()),
                        help="Export only the 96 request bodies for one model as JSON Lines.")
    args = parser.parse_args()
    if args.requests:
        for row in rows(FIXTURES):
            print(request(row, args.requests).decode("ascii"))
    else:
        print(json.dumps(summary(), indent=2))
