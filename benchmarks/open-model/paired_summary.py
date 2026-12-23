"""Compare paired scores and saved replies offline. Never run a generated program."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

import correct
import archive_prompts as generate
import read_score
import score

HERE = Path(__file__).resolve().parent
TOKENS = ("prompt_tokens", "completion_tokens")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def require(ok, path):
    if not ok:
        raise ValueError(f"Inconsistent paired evidence in {path}")


def check_writing(row, task, reply, path):
    require(row["reply_sha256"] == sha(reply["text"].encode()) and row["finish"] == reply["finish"], path)
    require(row["cases"] == len(task["cases"]) and 0 <= row["passed"] <= row["cases"], path)
    require(row["compiled"] or row["passed"] == 0, path)
    success = row["compiled"] and row["passed"] == row["cases"] and row.get("tests", True)
    signature = success and row["params_match"] and row.get("declares_helper", True)
    checked = signature and row.get("inline_tests", True)
    require((success, signature, checked) == (row["success"], row["signature_pass"], row["checked_pass"]), path)


def summarize(root, name, context, models, original=None, *, study="paired", quote=False, named=None,
              literal=False, reading_details=False, header=False):
    folder = root / name
    report = json.loads((root / f"{name}.json").read_bytes())
    reading = name.startswith("read-")
    suite = generate.suite_path(study, reading)
    if named is None:
        named = name == "read-named"
    data = suite.read_bytes()
    tasks = json.loads(data)
    ids = {t["id"] for t in tasks}
    guide = generate.archived_bytes(HERE / "contexts" / context)
    require((folder / "llms.txt").read_bytes() == guide, folder)
    require(len(ids) == len(tasks) and {p.stem for p in folder.glob("*.json")} == ids, folder)
    result = {"suite_sha256": sha(data), "context_sha256": sha(guide), "total": len(tasks)}
    if reading:
        rows = read_score.score(suite, folder)
        require(report == {"rows": rows, "correct": sum(r["success"] for r in rows), "total": len(tasks)}, folder)
        groups = sorted({r["group"] for r in rows})
        result["correct_by_group"] = {g: sum(r["success"] for r in rows if r["group"] == g) for g in groups}
        metrics = ("success",)
    else:
        rows = report
        metrics = ("compiled", "cases", "passed", "success", "signature_pass", "checked_pass")
    strict = study in ("cards", "focus", "fresh-v2")
    detailed = strict or study in ("mixed", "header", "compose")
    edited, unfinished = [], []
    before = json.loads((root / f"{original}.json").read_bytes()) if original else None
    for index, (task, row) in enumerate(zip(tasks, rows, strict=True)):
        path = folder / (task["id"] + ".json")
        reply = json.loads(path.read_bytes())
        if reading:
            prompt = generate.bound_prompt if named else generate.reading_prompt
            question = prompt(task["source"], task["args"])
        else:
            question = generate.writing_prompt(task, quote, literal=literal, header=header)
            check_writing(row, task, reply, path)
        models.add(reply["model"])
        require(task["id"] == row["id"] == reply["id"] and reply["prompt_sha256"] == sha(question.encode()), path)
        require(all(reply[k] == result[k] for k in ("suite_sha256", "context_sha256")), path)
        require(all(reply["usage"][k] == row[k] and type(row[k]) is int and row[k] >= 0 for k in TOKENS), path)
        if detailed:
            require(reply["finish"] in ("stop", "length"), path)
            require(row["completion_tokens"] <= (64 if reading else 384), path)
            if not reading:
                require(type(row["compiled"]) is bool and type(row["passed"]) is int, path)
                if row["compiled"]:
                    require(type(row.get("params_match")) is bool, path)
                    require(type(row.get("case_status_disagreement")) is bool, path)
                    require(type(row.get("inline_tests", True)) is bool, path)
                    if task.get("helper"):
                        require(type(row.get("declares_helper")) is bool, path)
            if reply["finish"] != "stop":
                unfinished.append(task["id"])
        if strict:
            # The generator has one text-only turn. Copies may only add byte edits.
            fields = {"id", "model", "prompt_sha256", "context_sha256", "suite_sha256", "usage", "finish", "text"}
            require(reply.keys() - {"seconds", "compiler_edits"} == fields, path)
            require(reply["usage"].get("total_tokens") == sum(row[k] for k in TOKENS), path)
            if not reading:
                # These studies have no dedicated tests task. Only compiled
                # helper answers have a declaration check in the saved score.
                require("tests" not in row, path)
                require(("declares_helper" in row) == (row["compiled"] and bool(task.get("helper"))), path)
                require(all(type(row[k]) is bool for k in ("success", "signature_pass", "checked_pass")), path)
                require(row.get("needs_source_review", False) is bool(task.get("helper") or task.get("loop")), path)
                require(not row.get("case_status_disagreement") or row["passed"] < row["cases"], path)
                require(row["compiled"] or "inline_tests" not in row, path)
        if original:
            # Only the text and the exact byte edits may change. No second completion.
            first = json.loads((root / original / path.name).read_bytes())
            if "compiler_edits" in reply:
                edits = reply["compiler_edits"]
                code = score.source(first["text"])
                if strict:
                    require(isinstance(edits, list) and 1 <= len(edits) <= 8, path)
                    for edit in edits:
                        require(edit.keys() == {"start", "end", "replace"}
                                and type(edit["start"]) is int and type(edit["end"]) is int
                                and isinstance(edit["replace"], str), path)
                fixed = correct.apply_edits(code, edits)
                require(edits and fixed != code, path)
                first.update(text=fixed, compiler_edits=edits)
                edited.append(task["id"])
            else:
                require(row == before[index], path)
            require(first == reply, path)
        else:
            require("compiler_edits" not in reply, path)
    result.update({k: sum(r[k] for r in rows) for k in metrics + TOKENS})
    result["correct_ids"] = [r["id"] for r in rows if r["success" if reading else "checked_pass"]]
    if not reading:
        result["compiled_ids"] = [r["id"] for r in rows if r["compiled"]]
        result["edited_ids"] = edited
        result["target_disagreements"] = [r["id"] for r in rows if r.get("case_status_disagreement")]
    if detailed and (not reading or reading_details):
        result["unfinished_ids"] = unfinished
    return result


def compare(left, right):
    before = set(left["correct_ids"])
    after = set(right["correct_ids"])
    changes = {"gained": sorted(after - before), "lost": sorted(before - after)}
    if "compiled_ids" in left:
        old, new = set(left["compiled_ids"]), set(right["compiled_ids"])
        changes.update(newly_compiled=sorted(new - old), stopped_compiling=sorted(old - new))
    return changes


def verify_prompts(blasto, study="paired"):
    """Check only the reviewed reading programs. Never pass model replies to the CLI."""
    guide = (HERE / "contexts/reading.txt").read_bytes().decode()
    with tempfile.TemporaryDirectory() as folder:
        source = Path(folder) / "sample.blasto"
        for task in json.loads(generate.suite_path(study, reading=True).read_bytes()):
            source.write_bytes(task["source"].encode())
            cmd = [blasto, "doc", "--read-prompt", source, "--json", "--", *task["args"]]
            result = json.loads(subprocess.check_output(cmd, cwd=folder, timeout=60))
            expected = [{"role": "system", "content": guide},
                        {"role": "user", "content": generate.bound_prompt(task["source"], task["args"])}]
            require(result["ok"] and result["schema"] == "blasto.read-prompt.v1"
                    and result["messages"] == expected, task["id"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("results", type=Path, help="Reply directories and matching <directory>.json scores")
    parser.add_argument("--blasto", type=Path, help="Also compare the CLI with the 32 measured reading prompts")
    args = parser.parse_args()
    root = args.results
    if args.blasto:
        verify_prompts(args.blasto.resolve())
    models, runs, changes = set(), {}, {}
    pairs = [("read-baseline", "read-guide"), ("read-guide", "read-named"), ("read-baseline", "read-named")]
    for key in ("baseline", "guide", "named"):
        context = "paired-llms.txt" if key == "baseline" else "reading.txt"
        runs[f"read-{key}"] = summarize(root, f"read-{key}", context, models)
    for key in ("baseline", "guide"):
        name = f"write-{key}"
        context = "paired-llms.txt" if key == "baseline" else "text.txt"
        runs[name] = summarize(root, name, context, models)
        for label in ("before", "after"):
            trial = f"{name}-{label}"
            runs[trial] = summarize(root, trial, context, models, original=name)
            edits = set(runs[trial]["edited_ids"])
            require(not edits.intersection(runs[name]["compiled_ids"]), root / trial)
            pairs.append((name, trial))
        pairs.append((name + "-before", name + "-after"))
    pairs.extend(("write-baseline" + s, "write-guide" + s) for s in ("", "-before", "-after"))
    require(len(models) == 1, root)
    for a, b in pairs:
        changes[f"{a} to {b}"] = compare(runs[a], runs[b])
    print(json.dumps({"model": models.pop(), "runs": runs, "changes": changes}, indent=2))


if __name__ == "__main__":
    main()
