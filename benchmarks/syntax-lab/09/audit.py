"""Verify completeness, original replies, saved observations and summary offline."""
import json

from plan import HERE, HOLE, digest, encode, frozen, load_row, messages_hash, render
from score import RAW, parens, within_hole
from summarize import summarize


def audit():
    plan, requests = frozen()
    cases = {c["id"]: c for c in plan["cases"]}
    data = [json.loads(line) for line in (HERE / "records.jsonl").read_bytes().splitlines()]
    reviews = json.loads((HERE / "inspection.json").read_bytes())
    for skill in ("write", "repair"):
        raw = [{k: r[k] for k in RAW} for r in data if r["skill"] == skill]
        if digest(encode(raw)) != reviews[skill]["sha256"]:
            raise ValueError(f"Unreviewed {skill} data")

    for req, r in zip(requests, data, strict=True):
        case = cases[req["id"]]
        row = load_row(case)
        if (any(r[k] != req[k] for k in ("id", "skill", "variant"))
                or r["messages_sha256"] != messages_hash(req)
                or r["family"] != case["family"]):
            raise ValueError("Mismatched record " + req["id"])
        skill, arm = r["skill"], r["variant"]
        use = r["usage"]
        if use is not None and (use["completion_tokens"] > req["max_tokens"]
                                or use["prompt_tokens"] + use["completion_tokens"] != use["total_tokens"]):
            raise ValueError("Inconsistent token counts")
        stop = r["finish"] == "stop"
        source, region = render(case, arm)
        text = r["text"].strip()
        if r["paren_pairs"] != parens(source if skill == "read" else text):
            raise ValueError("Inconsistent parentheses")
        if skill == "read":
            success = stop and r["text"] in (row["expected"], row["expected"] + "\n")
        else:
            key = r["id"] + ":" + arm
            eligible = stop and bool(text) and key not in reviews[skill]["skip"]
            program = text
            if skill == "repair":
                eligible &= within_hole(text)
                if r["protected"] != eligible or r["exact"] != (stop and text == region):
                    raise ValueError("Inconsistent restoration " + key)
                broken = source.replace(region, HOLE)
                if digest(broken) != case["broken_sha256"] or broken.count(HOLE) != 1:
                    raise ValueError("Changed repair boundary")
                program = broken.replace(HOLE, text)
            if r.get("program_sha256") != (digest(program) if eligible else None):
                raise ValueError("Changed program " + key)
            passed = 0
            if r["build"]:
                if not eligible:
                    raise ValueError("Unreviewed build")
                for (_, want), a, b in zip(row["cases"], r["runs"]["native"],
                                           r["runs"]["wasi"], strict=True):
                    passed += a == b == [0, want + "\n"]
            if r["total"] != len(row["cases"]) or r["passed"] != passed:
                raise ValueError("Inconsistent output checks " + key)
            success = (r["build"] and passed == r["total"] and r["signature"]
                       and not r["tests"] and key not in reviews[skill]["structure"])
        if success != r["success"] or success == bool(r["reason"]):
            raise ValueError("Inconsistent score " + r["id"])
    result = summarize(data)
    if result != json.loads((HERE / "results.json").read_bytes()):
        raise ValueError("Summary differs from records")
    print(f"Verified {len(data)} records and their paired summaries")


if __name__ == "__main__":
    audit()
