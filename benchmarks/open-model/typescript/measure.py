"""Offline paired benchmark. Review Blasto candidates separately before executing."""
import argparse
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import statistics
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import collect
from holdout import fixture, tasks
from probes import EXTRA, DEMONSTRATIONS
# This is the same reviewed native/WASI isolation boundary used by the compact trials.
import replay

PIN = "203c9df3f12365b463ad1925835cf2310002d1b6"
ARCHIVE = "experiments/typescript-blasto/study/"
CLI = HERE.parents[2] / "target/release/blasto"


def archive(name):
    raw = subprocess.check_output(["git", "--no-replace-objects", "show", f"{PIN}:{ARCHIVE}{name}"],
                                  cwd=HERE)
    return [json.loads(line) for line in raw.splitlines()]


def archived_fixtures():
    raw = (HERE / "pr117.jsonl").read_bytes()
    if hashlib.sha256(raw).hexdigest() != "286c97925341534ce9f56ae84ae9a33a977322c19af61c6f8d0f6dcab7cfeaee":
        raise ValueError("PR #117 fixtures changed")
    return {task["id"]: task for task in map(json.loads, raw.splitlines())}


def original():
    fixtures = archived_fixtures()
    rows = []
    for file, label, arm in [("records.jsonl", "familiar", "blasto"),
                             ("typescript.jsonl", "typescript", "typescript")]:
        for item in archive(file):
            if item["arm"] != label:
                continue
            task = fixtures[item["id"]]
            params = task["params"]
            if arm == "typescript":
                params = [[name, "number" if re.fullmatch(r"[iu]\d+", ty) else ty] for name, ty in params]
            cases = [(args, output.removesuffix("\n")) for args, output in task["cases"]]
            fields = ["model", "id", "skill", "finish_reason", "reply", "prompt_tokens",
                      "completion_tokens", "seconds", "batch_seconds"]
            rows.append(dict({k: item[k] for k in fields}, arm=arm, params=params, cases=cases,
                             bug=task.get("ts_broken" if arm == "typescript" else "broken"),
                             line=task.get("line")))
    return rows


def holdout(path, example=False, control=False):
    stamp = collect.verify(example, control)
    requests = {(model, arm, task["id"]): (fixture(task, arm), collect.digest(body))
                for model in collect.server.MODELS for task, arm, body in collect.trials(model, example, control)}
    rows = []
    for line in path.read_bytes().splitlines():
        row = json.loads(line)
        key = (row["model"], row["arm"], row["id"])
        if key not in requests:
            raise ValueError("Duplicate or unknown reply")
        task, prompt = requests.pop(key)
        limit = collect.LIMITS[task["skill"]]
        allowed = {"model", "arm", "skill", "id", "manifest_sha256", "prompt_sha256", "reply",
                   "finish_reason", "prompt_tokens", "completion_tokens", "seconds"}
        if (row.keys() != allowed or prompt != row["prompt_sha256"] or row["manifest_sha256"] != stamp
                or row["skill"] != task["skill"] or row["finish_reason"] not in ("stop", "length")
                or not isinstance(row["reply"], str) or len(row["reply"].encode()) > 8192
                or not 0 <= row["completion_tokens"] <= limit
                or not 0 < row["prompt_tokens"] <= 4096 - limit or not 0 <= row["seconds"] < 300):
            raise ValueError("Invalid or unmatched reply")
        params = [pair.split(": ") for pair in task["params"].split(", ")]
        rows.append(dict(row, params=params, cases=task["cases"], bug=task["bug"]))
    if requests:
        raise ValueError("Missing paired replies")
    return rows


def node(driver, inputs):
    result = subprocess.check_output(["node", driver], cwd=HERE, timeout=180,
                                     input=json.dumps(inputs).encode())
    return json.loads(result)


def proposal(row):
    if row["finish_reason"] != "stop":
        return None
    text = row["reply"]
    if row.get("line"):
        # PR #117 used a one-line replacement. Keep the exact original policy.
        lines = row["bug"].split("\n")
        change = text.removesuffix("\n").removesuffix("\r")
        if not change.strip() or change.splitlines() != [change]:
            return None
        lines[row["line"] - 1] = change
        return "\n".join(lines)
    fence = re.fullmatch(r"```\w*\n(.*)\n```", text.strip(), re.DOTALL)
    return fence[1] if fence else text


def prepare(rows):
    repairs, pairs = [], []
    for row in rows:
        if row["skill"] == "read":
            answer = row["cases"][0][1]
            row["exact"] = row["finish_reason"] == "stop" and row["reply"] in (answer, answer + "\n")
            continue
        row["source"] = proposal(row)
        if row["skill"] == "repair" and not row.get("line") and row["source"]:
            repairs.append(row)
            pairs.append([row["source"], row["bug"]])
    for row, copy in zip(repairs, node("scope.mjs", pairs), strict=True):
        row["source"] = copy


def static(rows):
    ts = [r for r in rows if r["arm"] == "typescript" and r.get("source")]
    inputs = [dict(source=r["source"], params=r["params"]) for r in ts]
    for row, result in zip(ts, node("static.mjs", inputs), strict=True):
        row.update(checked=result["checked"], contract=result["correct"],
                   types=result["checked"] and result["types"], names=result["checked"] and result["names"])


def task_for(row):
    return dict(params=[t for _, t in row["params"]], names=[n for n, _ in row["params"]],
                cases=row["cases"])


def inspect(command, rows):
    """No programs are run in this pass. Only check and optionally suggest."""
    selected = {}
    for row in rows:
        source = row.get("source")
        if row["arm"] != "blasto" or not source:
            continue
        if source not in selected:
            failed, _ = replay.run(command, task_for(row), source, "suggest")
            selected[source] = failed is None
        row["checked"] = selected[source]
    # Bind review to the exact checked sources and inputs, including repetitions.
    return b"".join((json.dumps(dict(source=r["source"], cases=r["cases"], model=r["model"],
                                     id=r["id"]), sort_keys=True) + "\n").encode()
                    for r in rows if r["arm"] == "blasto" and r.get("checked"))


def score(command, rows, review):
    if hashlib.sha256(inspect(command, rows)).hexdigest() != review:
        raise ValueError("Inspect the exact candidates and pass --reviewed-sha256 first")
    for row in rows:
        if row["arm"] != "blasto" or not row.get("checked"):
            continue
        task = task_for(row)
        result, _ = replay.run(command, task, row["source"], "verify")
        if not result["compiled"]:
            raise ValueError("Program changed between check and build")
        contract = result["params"] and result["names"]
        behavior = result["tests"] and result["passed"] == len(task["cases"])
        row.update(compiled=True, types=result["params"], names=result["names"], contract=contract,
                   behavior=behavior, complete=behavior and contract, disagreed=result["disagreement"])


def references(command, historical, audit=False):
    count = 0
    if historical:
        fixtures = archived_fixtures().values()
        rows = [(dict(r, cases=[(args, s.removesuffix("\n")) for args, s in r["cases"]]),
                 r["solution"], r.get("broken")) for r in fixtures]
    else:
        rows = []
        ts = []
        for task in tasks():
            if audit:
                task["cases"].extend(EXTRA.get(task["id"], []))
            for arm in collect.ARMS:
                r = fixture(task, arm)
                r["params"] = [p.split(": ") for p in r["params"].split(", ")]
                if arm == "blasto":
                    if audit and task["id"] in DEMONSTRATIONS:
                        args, actual, wanted = DEMONSTRATIONS[task["id"]]
                        for source, expected in [(r["code"], wanted), (r["bug"], actual)]:
                            example = dict(r, cases=[(args, expected)])
                            result, _ = replay.run(command, task_for(example), source, "verify")
                            if result["passed"] != 1:
                                raise ValueError(f"Invalid public example for {task['id']}")
                    rows.append((r, r["code"], r["bug"]))
                else:
                    ts.extend(dict(source=r[k], params=r["params"]) for k in ("code", "bug") if r[k])
        if not all(check["correct"] for check in node("static.mjs", ts)):
            raise ValueError("Invalid TypeScript oracle")
    for row, solution, broken in rows:
        for source, correct in [(solution, True), (broken, False)]:
            if not source:
                continue
            result, _ = replay.run(command, task_for(row), source, "verify")
            if (not all(result[k] for k in ["compiled", "params", "names", "tests"])
                    or (result["passed"] == len(row["cases"])) != correct or result["disagreement"]):
                raise ValueError((row["id"], source, result))
            count += 1
    print(f"Checked {count} Blasto fixtures on native Linux and WASI.")


def report(rows, static_only):
    metrics = ["exact", "checked", "types", "names", "contract", "compiled", "behavior", "complete", "disagreed"]
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["model", "arm", "skill", "attempts", "truncated", "candidates", *metrics,
                     "prompt_tokens", "completion_tokens", "median_request_ms", "batch_seconds"])
    for key in sorted({(r["model"], r["arm"], r["skill"]) for r in rows}):
        model, arm, skill = key
        group = [r for r in rows if key == (r["model"], r["arm"], r["skill"])]
        if static_only and arm == "blasto" and skill != "read":
            continue
        scores = []
        for field in metrics:
            measured = ((field == "exact") == (skill == "read") and
                        (arm == "blasto" or field not in ("compiled", "behavior", "complete", "disagreed")))
            scores.append(sum(bool(r.get(field)) for r in group) if measured else "")
        writer.writerow([*key, len(group), sum(r["finish_reason"] != "stop" for r in group),
                         "" if skill == "read" else sum(bool(r.get("source")) for r in group), *scores,
                         sum(r["prompt_tokens"] for r in group), sum(r["completion_tokens"] for r in group),
                         round(statistics.median(r["seconds"] for r in group) * 1000),
                         round(group[0].get("batch_seconds", sum(r["seconds"] for r in group)), 3)])


def main():
    p = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    p.add_argument("mode", choices=["static", "inspect", "score", "references"])
    suite = p.add_mutually_exclusive_group()
    suite.add_argument("--pr117", action="store_true")
    suite.add_argument("--example", action="store_true", help="Post-hoc repair prompts with a public example")
    suite.add_argument("--control", action="store_true", help="Same post-hoc tasks without a public example")
    p.add_argument("--audit", action="store_true", help="Supplementary boundary cases for repairs")
    p.add_argument("--journal", type=Path)
    p.add_argument("--blasto", type=Path, default=CLI)
    p.add_argument("--reviewed-sha256")
    p.add_argument("--details", type=Path)
    args = p.parse_args()
    if "CI" in os.environ or "GITHUB_ACTIONS" in os.environ:
        p.error("Manual offline benchmark only")
    if (args.mode == "score") != bool(args.reviewed_sha256):
        p.error("Use --reviewed-sha256 only for score")
    if args.pr117 and (args.audit or args.journal):
        p.error("PR #117 always uses its original cases and journal")
    if args.mode == "references":
        return references(replay.sandbox(args.blasto), args.pr117, args.audit)
    name = "example" if args.example else "control" if args.control else "holdout"
    journal = args.journal or HERE / f"{name}.jsonl"
    rows = original() if args.pr117 else holdout(journal, args.example, args.control)
    if args.audit:
        rows = [r for r in rows if r["skill"] == "repair"]
        for row in rows:
            row["cases"] = row["cases"] + EXTRA[row["id"]]
    prepare(rows)
    if args.mode == "inspect":
        return sys.stdout.buffer.write(inspect(replay.sandbox(args.blasto), rows))
    static(rows)
    if args.mode == "score":
        score(replay.sandbox(args.blasto), rows, args.reviewed_sha256)
    if args.details:
        with args.details.open("x") as f:
            for row in rows:
                print(json.dumps({k: v for k, v in row.items() if k not in
                                  ("source", "reply", "bug", "cases", "params")}), file=f)
    report(rows, args.mode == "static")


if __name__ == "__main__":
    main()
