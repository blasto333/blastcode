"""Run trusted references or a digest-bound batch of manually inspected responses."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from endings import Line, STATEMENTS, diagnostics, lower, render
from experiment import ARMS, PRIMARY, REPEAT, digest, encode, frozen, request, select, verify_pair
from isolate import run_reviewed


def extract(text):
    fence = re.fullmatch(r"```\w*\n(.*)\n```", text.strip(), re.S)
    return fence[1] if fence else text


def candidate(row, arm, reply):
    """Apply only the allowed extraction and splice. Always diagnose the proposal."""
    if reply["finish"] == "interrupted":
        return {"rejection": "interrupted"}, None
    text = extract(reply["text"])
    problem = None
    info = {}
    if row["skill"] == "repair":
        original = render(row["source"], arm)
        lines = original.split("\n")
        index = row["line"] - 1
        line = text.removesuffix("\n")
        if "\n" in line or "\r" in line:
            problem = "outside one-line edit"
            # Descriptive only. Never salvage a line from a full-file response.
            info["whole_copy"] = line == original.removesuffix("\n")
        else:
            try:
                if Line(line).form() not in STATEMENTS:
                    problem = "not a statement"
            except (ValueError, RecursionError):
                problem = "not a statement"
        lines[index] = line
        text = "\n".join(lines)
        info["exact"] = original == text
    info.update(diagnostics(text, arm))
    if reply["finish"] != "stop":
        problem = "unfinished"
    if not problem:
        try:
            code = lower(text, arm)
            info["source_sha256"] = digest(code)
            return info, code
        except ValueError as exc:
            problem = str(exc)
    info["rejection"] = problem
    return info, None


def validate(plan, task, arm, reply, model):
    if (reply["skill"], reply["id"], reply["arm"], reply["model"]) != (
            task["skill"], task["id"], arm, model):
        raise ValueError("answer identity")
    if reply["request_sha256"] != digest(encode(request(plan, task, arm, model))):
        raise ValueError("request hash")
    if reply.get("finish") == "interrupted" and reply["text"] is None and reply["usage"] is None:
        return
    usage = reply["usage"]
    if usage["total_tokens"] != usage["prompt_tokens"] + usage["completion_tokens"]:
        raise ValueError("token counts")


def batch(plan, directory, skill, arm, model):
    replies = []
    for task in plan["tasks"]:
        if task["skill"] == skill:
            path = directory / f"{skill}-{arm}-{task['id']}.json"
            reply = json.loads(path.read_text())
            # A reservation without a reply is a spent attempt. Never resubmit it.
            if not {"text", "usage", "finish"}.intersection(reply):
                reply.update(finish="interrupted", text=None, usage=None)
            validate(plan, task, arm, reply, model)
            replies.append(reply)
    return replies


def execute(job, out, image):
    key, row, code = job
    path = out / (key + ".json")
    inputs = [args for args, _ in row["cases"]]
    identity = digest(encode([code, inputs]))
    if path.exists():
        if json.loads(path.read_text())["input_sha256"] != identity:
            raise ValueError(f"stale measurement {key}")
        return
    result = run_reviewed(code, inputs, image=image)
    result["input_sha256"] = identity
    with path.open("x") as f:
        f.write(encode(result) + "\n")
    print(key, result["check"], result["error"], flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("skill", choices=["references", "writing", "repair"])
    parser.add_argument("--arm", choices=ARMS)
    parser.add_argument("--model", choices=[PRIMARY, REPEAT], default=PRIMARY)
    parser.add_argument("--answers", type=Path)
    parser.add_argument("--reviewed", help="Digest of the batch you inspected and cleared")
    parser.add_argument("--unsafe", nargs="*", default=[], help="Reject these IDs even if parseable")
    parser.add_argument("--out", type=Path)
    parser.add_argument("--image")
    args = parser.parse_args()
    plan = frozen()
    rows = {r["id"]: r for r in select()[0]}
    jobs = []
    if args.skill == "references":
        jobs = [("ref-" + r["id"], r, verify_pair(r["source"])) for r in rows.values()]
    else:
        if not (args.answers and args.arm):
            parser.error("supply --arm and --answers")
        replies = batch(plan, args.answers, args.skill, args.arm, args.model)
        fingerprint = digest(encode(replies))
        for reply in replies:
            name = reply["id"]
            row = rows[name]
            info, code = candidate(row, args.arm, reply)
            if not args.reviewed:
                print(name, info.get("rejection", "inspect"), json.dumps(reply["text"], ensure_ascii=False))
            if code is not None and name not in args.unsafe:
                jobs.append((args.arm + "-" + name, row, code))
        if not args.reviewed:
            print("Inspect before compiling. Batch SHA-256", fingerprint)
            return
        if fingerprint != args.reviewed:
            parser.error("reviewed answers changed")
    if not args.image or not args.out:
        parser.error("supply --image and --out")
    args.out.mkdir(parents=True, exist_ok=True)
    with ThreadPoolExecutor(max_workers=2) as pool:
        list(pool.map(lambda job: execute(job, args.out, args.image), jobs))


if __name__ == "__main__":
    main()
