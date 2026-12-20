"""Replay the Blasto arms or statically check independent TypeScript answers."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

import collect
import score
import typescript_control as control

HERE = collect.HERE
REAL = {t["id"]: t for t in control.real_tasks()}


def static(entries):
    answers = [dict(source=source, params=task["params"]) for task, source in entries]
    result = subprocess.run(["node", "static.mjs"], cwd=HERE, input=json.dumps(answers).encode(),
                            stdout=subprocess.PIPE, timeout=180, check=True)
    return json.loads(result.stdout)


def references(jobs):
    samples = [(t, t[k]) for t in REAL.values() for k in ("source", "broken") if k in t]
    for (task, _), check in zip(samples, static(samples), strict=True):
        if not check["correct"]:
            raise ValueError(f"Static error in {task['id']}: {check}")
    expanded = ((dict(row, arm="expanded"), source) for row, source in score.references(score.SUITE)
                if row["arm"] == "familiar")
    rows = list(score.prepare(expanded))
    score.evaluate(rows, None, jobs)
    for row, _, _ in rows:
        if not score.valid_reference(row):
            raise ValueError(f"Expanded reference failed: {row}")
    print(f"Checked {len(samples)} TypeScript files and tested {len(rows)} expanded files on both targets.")


def real_rows(paths):
    stamp = control.verify()
    for path in paths:
        for line in path.read_bytes().splitlines():
            row = json.loads(line)
            if row.keys() != score.FIELDS or not isinstance(row["reply"], str):
                raise ValueError("Expected raw TypeScript answers")
            task = REAL[row["id"]]
            if (row["arm"] != "typescript" or row["model"] not in collect.MODELS
                    or row["skill"] != task["skill"] or row["manifest_sha256"] != stamp
                    or row["prompt_sha256"] != collect.digest(control.request(row["model"], task))):
                raise ValueError("Wrong TypeScript prompt or study")
            yield row


def check_typescript(rows):
    # A correct reading is a prediction against the frozen oracle. A clean tsc
    # result is never a behavioral success, including for the buggy starters.
    pending = []
    for row in rows:
        task = REAL[row["id"]]
        if row["skill"] == "read":
            expected = task["cases"][0][1]
            row["correct"] = (row["finish_reason"] == "stop"
                              and row["reply"] in (expected, expected.removesuffix("\n")))
            continue
        if row["finish_reason"] != "stop":
            row["error"] = "truncated"
        else:
            if row["skill"] == "repair":
                task = dict(task, broken={"typescript": task["broken"]})
            source = score.proposal(row, task)
            if source:
                pending.append((row, task, source))
                continue
            row["error"] = "invalid_edit" if row["skill"] == "repair" else "empty"
        row.update(checked=False, names=False, types=False, contract=False)
    if pending:
        checks = static([(task, source) for _, task, source in pending])
        for (row, _, _), check in zip(pending, checks, strict=True):
            row.update(contract=check.pop("correct"), **check)
            if not row["checked"]:
                row.update(names=False, types=False)


def blasto_rows():
    # Restart from the raw fields only. Never take scores or approvals from disk.
    for row, source in score.replies([HERE / "records.jsonl"], score.SUITE, saved=True):
        if row["arm"] in ("current", "familiar"):
            yield row, source
        if row["arm"] == "familiar":
            yield dict(row, arm="expanded"), source


def inspect(rows):
    seen = set()
    for row, source, code in rows:
        if code and row["review_sha256"] not in seen:
            seen.add(row["review_sha256"])
            print(json.dumps(dict(sha256=row["review_sha256"], source=source, blasto=code)))


def replay(rows, approved, jobs):
    score.evaluate(rows, approved, jobs)
    # Keep metadata checking distinct from building. A build can still fail
    # during code generation, for example on a constant division by zero.
    checked = {}
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        for row, _, code in rows:
            if row["skill"] == "read":
                continue
            row["checked"] = False
            if code and row["review_sha256"] in approved:
                if code not in checked:
                    (work / "main.blasto").write_text(code, encoding="utf-8")
                    checked[code] = score.compiler(work, "check", "--json").returncode == 0
                row["checked"] = checked[code]
            row["contract"] = row["checked"] and row["types"] and row["names"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jobs", type=int, default=2)
    modes = parser.add_subparsers(dest="mode", required=True)
    modes.add_parser("references")
    modes.add_parser("prepare")
    modes.add_parser("replay").add_argument("--reviewed", required=True, type=Path)
    modes.add_parser("typescript").add_argument("files", type=Path, nargs="+")
    args = parser.parse_args()
    control.verify()
    if args.mode == "references":
        return references(args.jobs)
    if args.mode == "typescript":
        rows = list(real_rows(args.files))
        check_typescript(rows)
        for row in rows:
            print(json.dumps(row))
        return
    rows = list(score.prepare(blasto_rows()))
    if args.mode == "prepare":
        return inspect(rows)
    replay(rows, set(args.reviewed.read_text().splitlines()), args.jobs)
    for row, _, _ in rows:
        # The original prompts, timings and replies are saved in records.jsonl.
        keep = {"id", "model", "arm"}
        result = {k: v for k, v in row.items() if k not in score.FIELDS or k in keep}
        print(json.dumps(result, sort_keys=True))


if __name__ == "__main__":
    main()
