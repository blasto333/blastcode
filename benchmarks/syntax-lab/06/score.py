"""Score the reviewed copies, never the original exercise files. No model calls."""
import argparse
import json
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from dialect import lower, updates, variant
from execute import evaluate, suggest
from study import HERE, SITE, damage, digest, encoded, fixtures, spelling


def unfence(text):
    match = re.fullmatch(r"```\w*\n(.*)\n```", text.strip(), re.DOTALL)
    return match[1] if match else text


def reject(reason):
    return dict(success=False, compiled=False, passed=0, type_error=False,
                signature_error=False, rejection=reason)


def run(program, pair):
    outcome = evaluate(program, pair["cases"], pair["params"])
    outcome["signature_error"] = any(d["code"] == "signature" for d in outcome["diagnostics"])
    outcome["program_sha256"] = digest(program)
    return outcome


def repair(pair, reply, row, *, check):
    arm = reply["arm"]
    source = row["source"]
    before, _, after = damage(source, arm)
    intended = spelling(source, arm)[len(before):-len(after)]
    statement = unfence(reply["text"]).strip()
    site = SITE.search(source)
    name, amount = site[3], site[4]
    # Fail closed. Allow one assignment of an atom or a sum of two atoms.
    # Keep even indentation, the terminating newline and other updates protected.
    match = re.fullmatch(rf'{re.escape(name)}[ \t]*(=|\+=)[ \t]*(\w+|"[^"\n]*")'
                         r'(?:[ \t]*\+[ \t]*(\w+))?[ \t]*;', statement, re.ASCII)
    # Count visible updates even in rejected multi-line answers. Never apply or
    # extract a line from them. Manual review checks these line-level labels.
    target = re.escape(name)
    operand = re.escape(amount)
    operator = rf"=\s*{target}\s*\+" if arm == "current" else r"\+="
    exact = rf"{target}\s*{operator}\s*{operand}\s*;"
    unchanged = rf"{target}\s*=\s*{operand}\s*;"
    lines = [line.partition("//")[0].strip() for line in statement.splitlines()]
    detail = dict(raw_restore=reply["text"] == intended, exact_restore=statement == intended,
                  format_reject=not match, extra_lines=len(lines) > 1,
                  full_copy=statement == spelling(source, arm).strip(),
                  exact_update=any(re.fullmatch(exact, line) for line in lines),
                  overwrite=any(re.fullmatch(unchanged, line) for line in lines))
    if not match:
        return reject("not one allowed statement") | detail
    op, left, right = match.groups()
    detail["overwrite"] = op == "=" and name not in (left, right)
    detail["exact_update"] = ((op, left, right) == (("=", name, amount) if arm == "current"
                                                    else ("+=", amount, None)))
    if reply["finish"] != "stop":
        return reject("unfinished") | detail
    try:
        program = lower(before + statement + after, arm)
    except ValueError as exc:
        return reject(str(exc)) | detail
    outcome = check(program, pair)
    outcome["success"] &= detail["exact_update"]
    return outcome | detail


def writing(pair, arm, source, review, *, check):
    detail = dict(exact_update=False, overwrite=review["overwrite"], structure=review["structure"])
    try:
        program = lower(source, arm)
    except ValueError as exc:
        return reject(str(exc)) | detail
    found = updates(source, arm)
    # A reviewer identifies the relevant accumulator and amount in each answer.
    # Unrelated updates, such as an index increment, cannot earn credit.
    expected = review["update"]
    detail["exact_update"] = expected is not None and tuple(expected) in found
    outcome = check(program, pair)
    # A parse failure can still show a clear signature mismatch on inspection.
    if review.get("signature_mismatch"):
        outcome["signature_error"] = True
        outcome["success"] = False
    outcome["success"] &= detail["structure"] and detail["exact_update"]
    return outcome | detail


def suggested_copy(source, arm):
    try:
        program = lower(source, arm)
    except ValueError:
        # The unchanged compiler can diagnose e.g. += in a current-arm reply.
        return suggest(source)
    proposal = suggest(program)
    if proposal is None or arm == "current":
        return proposal
    # Return to the displayed spelling only for already lowered plus sites.
    if updates(program, "current") != updates(proposal, "current"):
        raise ValueError("Compiler changed the experimental updates")
    return variant(proposal)


def assess(pair, reply, row, review, *, check):
    label = pair["id"] + ":" + reply["arm"]
    if label in review["skip"]:
        return reject("not approved")
    if pair["skill"] == "repair":
        return repair(pair, reply, row, check=check)
    if reply["finish"] != "stop":
        return reject("unfinished")
    return writing(pair, reply["arm"], unfence(reply["text"]), review["answers"][label], check=check)


def score(skill, destination):
    from summary import answers
    path = HERE / f"{skill}.jsonl"
    review = json.loads((HERE / "review.json").read_text())[skill]
    if digest(path.read_text()) != review["sha256"]:
        raise ValueError("Replies do not match reviewed file")
    rows = {key: row for _, key, row in fixtures()}
    # Validate the entire series before compiling anything.
    pending = list(answers(path, [skill]))
    with destination.open("x") as out:
        for pair, reply in pending:
            arm, key = reply["arm"], pair["id"]
            first = assess(pair, reply, rows[key], review, check=run)
            result = dict(id=key, arm=arm, first=first)
            if (skill == "write" and not first["compiled"] and reply["finish"] == "stop"
                    and f"{key}:{arm}" not in review["skip"]):
                proposal = suggested_copy(unfence(reply["text"]), arm)
                if proposal is not None:
                    result["suggestion"] = proposal
            print(encoded(result), file=out, flush=True)


def corrections(path, destination):
    """Check only the separately inspected compiler copies, without a second suggestion."""
    from summary import answers
    review = json.loads((HERE / "review.json").read_text())["write"]
    pairs = list(answers(HERE / "write.jsonl", ["write"]))
    with destination.open("x") as out:
        for (pair, reply), line in zip(pairs, path.read_text().splitlines(), strict=True):
            result = json.loads(line)
            if (result["id"], result["arm"]) != (pair["id"], reply["arm"]):
                raise ValueError("Mismatched correction")
            if "suggestion" in result:
                meta = review["edits"][pair["id"] + ":" + reply["arm"]]
                if meta["sha256"] != digest(result["suggestion"]):
                    raise ValueError("Unreviewed compiler proposal")
                if meta["approved"]:
                    result["corrected"] = writing(pair, reply["arm"], result["suggestion"], meta, check=run)
            print(encoded(result), file=out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--reviewed", choices=("write", "repair"))
    action.add_argument("--corrections", type=Path)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    if args.reviewed:
        score(args.reviewed, args.out)
    else:
        corrections(args.corrections, args.out)
