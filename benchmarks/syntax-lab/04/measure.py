"""Local measurements on reviewed copies only. See REVIEW.md before use."""
import argparse
import json
from pathlib import Path

import evaluate
from spellings import lower, translate
from study import digest, verify


def references(requests):
    # Both arms produce byte-identical compiler input. Run that input once.
    for (skill, key, arm), (row, _) in requests.items():
        if skill == "repair" or arm != "short":
            continue
        original = row["source"]
        if lower(translate(original), "long") != lower(original, "short"):
            raise ValueError(key)
        report = evaluate.score(row, original, "short", reviewed=True, requirements_ok=True)
        if not report["complete"]:
            raise ValueError((key, report))
        print(key, report["passed"], flush=True)


def collect(directory, requests, skills):
    for identity, (_, body) in requests.items():
        skill, key, arm = identity
        if skill not in skills:
            continue
        record = json.loads((directory / (digest(identity) + ".json")).read_text())
        if (record["skill"], record["key"], record["arm"]) != identity or record["request_sha256"] != digest(body):
            raise ValueError(identity)
        yield record


def writing(records, requests, decisions, corrections):
    """Keep decisions bound to the exact reviewed source, including presentation."""
    for record in records:
        if record["skill"] != "writing":
            continue
        arm = record["arm"]
        task, body = requests["writing", record["key"], arm]
        if record["request_sha256"] != digest(body):
            raise ValueError("request is outside the frozen plan")
        if corrections:
            if "suggestion" not in record["first"]:
                continue
            text = record["first"]["suggestion"]
            field = "corrected"
        else:
            record.pop("corrected", None)
            text = record["text"]
            field = "first"
        review = decisions[record["key"]][arm][field]
        if review["sha256"] != digest(text):
            raise ValueError("reply changed since review")
        if record["finish"] != "stop" or review["safe"] is not True:
            report = dict(compiled=False, complete=False, passed=0, cases=len(task["cases"]),
                          error="unfinished" if record["finish"] != "stop" else "unsafe")
        else:
            code = text if corrections else evaluate.unfence(text)
            report = evaluate.score(task, code, arm, reviewed=True, suggest=not corrections,
                                    requirements_ok=review.get("requirements_ok"))
        record[field] = report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--reviewed-references", action="store_true")
    mode.add_argument("--collect", type=Path, metavar="REPLY_DIR")
    mode.add_argument("--reviewed-writing", type=Path, metavar="REVIEW_JSON")
    mode.add_argument("--reviewed-copies", type=Path, metavar="REVIEW_JSON")
    parser.add_argument("--skills", nargs="+", default=["reading", "writing", "repair"])
    parser.add_argument("--records", type=Path, help="JSONL input for writing or copies")
    args = parser.parse_args()
    _, requests = verify()
    if args.reviewed_references:
        return references(requests)
    if args.collect:
        records = collect(args.collect, requests, args.skills)
    else:
        review = json.loads((args.reviewed_writing or args.reviewed_copies).read_text())
        records = [json.loads(line) for line in args.records.read_text().splitlines()]
        writing(records, requests, review, bool(args.reviewed_copies))
    for record in records:
        print(json.dumps(record, ensure_ascii=False))


if __name__ == "__main__":
    main()
