"""Freeze benchmark requests and obtain one answer per arm from loopback only."""
import argparse
import hashlib
import http.client
import json
from pathlib import Path
import subprocess
import time

from spelling import feature_spans, to_alternative, translate


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
PLAN = HERE / "protocol.json"
CONDITIONS = ("baseline", "alternative")
COMPILER = "900e0cbce6f309ec62406faf692cfc38e03b9f2a"
PROTOCOL = "56f31debff0de19be12265c1f33cfac3e9c2ea23"
EXAMPLES = "benchmarks/open-model/contexts/cards.txt"
MODEL = {
    "name": "qwen2.5-coder-1.5b-instruct",
    "weights": "Qwen2.5-Coder-1.5B-Instruct Q4_K_M",
    "revision": "f86cb2c1fa58255f8052cc32aeede1b7482d4361",
    "sha256": "cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046",
    "runtime": "llama.cpp b8076",
    "runtime_archive_sha256": "76ea35f22639c3bdf4524f0e1248d6bad0b2e758c0f898bc29611b9bdcc73e44",
    "context": 4096,
    "threads": 4,
    "parallel_slots": 1,
    "gpu_layers": 0,
    "seed": 42,
    "temperature": 0,
    "cache_prompt": False,
    "max_tokens": {"reading": 64, "writing": 384, "repair": 384},
}

SCORING = {
    "reading": "Stopped, exact UTF-8 output with one optional final LF. No fence removal.",
    "writing": (
        "Stopped, at least one exercised label-plus-name output uses the required spelling, safe inspection, "
        "native and WASI first-answer build and exit zero with exact stdout including final LF "
        "for every saved input, exact main signature and required helper/loop behavior. "
        "Builds and complete programs counted separately."
    ),
    "repair": (
        "Remove the last ')' at the first eligible call in both versions. Ask once to restore it. "
        "Protect every byte outside that call, require the replacement span to be one eligible print call, "
        "and require safe inspection and every saved output exactly on native and WASI. "
        "Record exact restoration both raw and after the same optional outer-fence removal as writing."
    ),
    "extract": "Remove at most one complete bare or blasto Markdown fence on lines of its own for program replies, preserving interior bytes.",
    "spacing": (
        "For reading, compare after removal of at most one final LF from the reply. "
        "For writing and repair, compare each available successful target execution independently. "
        "Pair ordered lines with identical non-space bytes and count missing ASCII spaces in corresponding byte gaps. "
        "This is a lower bound when characters other than spaces also differ."
    ),
    "lines": "Count surplus LF-delimited physical lines per target. Empty stdout has zero lines. One trailing LF terminates the last line.",
    "pairing": (
        "All selected IDs remain in the denominator, including missing, truncated, unsafe and failed replies. "
        "Count baseline-only and alternative-only successes, both and neither. "
        "Report prompt and completion tokens and their combined total per successful task, and family counts. "
        "Use the exact two-sided sign test on discordant pairs descriptively."
    ),
    "compiler_correction": "No compiler correction or model retry is planned. Lower only the alternative spelling to the pinned compiler form.",
    "decision": (
        "Keep for a clear overall lack of improvement or consequential regressions. "
        "Advance only for independent confirmation if both reading and writing improve with no loss in safe repair "
        "or verified behavior. Defer for conflicting evidence or an execution blocker. "
        "Shared public families limit inference. The first run is exploratory and is never repeated to improve scores."
    ),
}


def digest(contents):
    return hashlib.sha256(contents).hexdigest()


def canonical(record):
    return json.dumps(record, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()


def dump(path, record):
    path.write_text(json.dumps(record, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def git_bytes(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


def contexts(examples):
    excerpt = examples.split("One print per line of output.", 1)[1].split("\n", 1)[1]
    common = (
        "Use Blasto. Typed main parameters are the command-line arguments in order. "
        "Each print adds one newline after its values. Keep spaces and punctuation inside quotes. "
        "Use the shown spelling for a print with a literal prefix followed by a simple name. "
        "Other print calls work normally.\n"
    )
    baseline = common + (
        "Give the literal and the name as two arguments separated by a comma. "
        "Blasto joins the pieces with no added space.\n"
    ) + excerpt
    alternative = common + (
        "Give one string with the bare name in braces at its end. "
        "Blasto joins the pieces with no added space.\n"
    ) + to_alternative(excerpt)
    return {"baseline": baseline, "alternative": alternative}


def prompts(skill, task, source, condition):
    if skill == "reading":
        user = (
            "Read this Blasto program. What does it print? Return only the exact output, "
            "without Markdown or explanation. Command-line arguments in order as JSON: "
            + json.dumps(task["args"], ensure_ascii=False) + "\n\n" + source
        )
        return user, None
    if skill == "writing":
        user = (
            "Write a complete Blasto program in a single .blasto file. Return only source code, "
            "without Markdown, tests or explanation. Use the shown spelling for at least one "
            "print that joins a literal prefix and a simple name.\n\n" + task["task"]
        )
        return user, None
    start, end = feature_spans(source, condition)[0]
    if source[end - 1] != ")":
        raise ValueError("Expected the eligible call to end in ')'")
    damaged = source[:end - 1] + source[end:]
    user = (
        "The first print that joins a literal prefix and a simple name is missing its closing "
        "parenthesis. Restore that one character. Return the complete Blasto source without "
        "Markdown or explanation. Preserve all other code and whitespace.\n\n" + damaged
    )
    return user, {"damaged_source": damaged, "editable_span": [start, end - 1]}


def request(model, skill, context, user):
    return {
        "model": model["name"], "seed": model["seed"], "temperature": model["temperature"],
        "max_tokens": model["max_tokens"][skill], "cache_prompt": model["cache_prompt"],
        "messages": [{"role": "system", "content": context}, {"role": "user", "content": user}],
    }


def freeze():
    if git_bytes("branch", "--show-current").strip() != b"codex/syntax-01":
        raise SystemExit("Freeze on codex/syntax-01")
    if git_bytes("merge-base", "HEAD", "origin/main").strip().decode() != COMPILER:
        raise SystemExit("Unexpected experiment base")
    if PLAN.exists():
        raise SystemExit("The plan already exists")
    selection_path = HERE / "selection.json"
    selection_bytes = selection_path.read_bytes()
    selection = json.loads(selection_bytes)
    if selection["snapshot"] != COMPILER:
        raise ValueError("Unexpected selection snapshot")
    for corpus in selection["corpora"]:
        data = git_bytes("show", f"{COMPILER}:{corpus['path']}")
        if digest(data) != corpus["sha256"]:
            raise ValueError(f"Corpus hash mismatch: {corpus['path']}")
    example_bytes = git_bytes("show", f"{COMPILER}:{EXAMPLES}")
    context = contexts(example_bytes.decode())
    pairs = {}
    for skill, entries in selection["selected"].items():
        pairs[skill] = []
        for entry in entries:
            tasks = json.loads(git_bytes("show", f"{COMPILER}:{entry['path']}"))
            task, = (row for row in tasks if row["id"] == entry["id"])
            if digest(canonical(task)) != entry["row_sha256"]:
                raise ValueError(f"Row hash mismatch: {entry['key']}")
            baseline = task["source"]
            if digest(baseline.encode()) != entry["source_sha256"]:
                raise ValueError(f"Source hash mismatch: {entry['key']}")
            alternative = to_alternative(baseline)
            translate(baseline, "baseline")
            translate(alternative, "alternative")
            programs = {"baseline": baseline, "alternative": alternative}
            if skill == "reading":
                cases = [{"args": task["args"], "expected": task["expected"] + "\n"}]
            else:
                cases = [{"args": args, "expected": expected + "\n"} for args, expected in task["cases"]]
            pair = {"id": entry["key"], "family": entry["family"], "cases": cases, "arms": {}}
            if skill != "reading":
                pair["main_parameters"] = baseline.split("fn main(", 1)[1].split(")", 1)[0]
                pair["parameter_types"] = task["params"]
            for condition, source in programs.items():
                user, repair = prompts(skill, task, source, condition)
                arm = {
                    "reference": source, "source_sha256": digest(source.encode()),
                    "user_prompt": user,
                    "request_sha256": digest(canonical(request(MODEL, skill, context[condition], user))),
                }
                if repair is not None:
                    arm.update(repair)
                pair["arms"][condition] = arm
            pairs[skill].append(pair)
    dump(PLAN, {
        "session": "01", "shared_protocol_commit": PROTOCOL,
        "compiler_and_data_commit": COMPILER, "branch": "codex/syntax-01",
        "scope": selection["scope"],
        "selection_sha256": digest(selection_bytes),
        "labels": {"baseline": 'print("Seat ", n)', "alternative": 'print("Seat {n}")'},
        "population": "Existing public examples. Repair uses the writing references. Training rows excluded.",
        "execution": {
            "compiler": COMPILER, "rust": "1.88.0", "targets": ["native Linux", "WASI wasm32-wasip1"],
            "policy": "Review source before compiling. Run in a disposable credential-free sandbox without network or repo mounts.",
            "checks": "Verify both forms against frozen outputs and reject wrong or ambiguous spellings. Record target results separately.",
        },
        "examples": {"path": EXAMPLES, "sha256": digest(example_bytes)},
        "model": MODEL, "system_prompts": context, "pairs": pairs, "scoring": SCORING,
    })


def local_answer(port, payload):
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=240)
    try:
        connection.request("POST", "/v1/chat/completions", payload, {"Content-Type": "application/json"})
        response = connection.getresponse()
        if response.status != 200:
            raise ValueError(f"Local model returned HTTP {response.status}")
        result = json.loads(response.read(1024 * 1024))
    finally:
        connection.close()
    answer, = result["choices"]
    text = answer["message"]["content"]
    if not isinstance(text, str):
        raise ValueError("Missing text reply")
    return {"finish": answer["finish_reason"], "text": text, "usage": result["usage"]}


def infer(args):
    relative = PLAN.relative_to(ROOT).as_posix()
    committed = git_bytes("show", f"{args.frozen_commit}:{relative}")
    if committed != PLAN.read_bytes():
        raise SystemExit("Working plan differs from frozen commit")
    if not args.output.is_absolute() or args.output.parent.is_relative_to(ROOT):
        raise SystemExit("Write raw inference records to an absolute path outside the checkout")
    plan = json.loads(committed)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    with args.output.open("x", encoding="utf-8", newline="\n") as records:
        for skill, pairs in plan["pairs"].items():
            for index, pair in enumerate(pairs):
                order = CONDITIONS if index % 2 == 0 else CONDITIONS[::-1]
                for condition in order:
                    arm = pair["arms"][condition]
                    context = plan["system_prompts"][condition]
                    payload = canonical(request(plan["model"], skill, context, arm["user_prompt"]))
                    if digest(payload) != arm["request_sha256"]:
                        raise ValueError("Frozen request hash mismatch")
                    row = {
                        "skill": skill, "id": pair["id"], "condition": condition,
                        "request_sha256": arm["request_sha256"],
                    }
                    start = time.monotonic()
                    try:
                        row.update(local_answer(args.port, payload))
                    except (OSError, ValueError, KeyError, TypeError, http.client.HTTPException) as error:
                        row["error"] = f"{type(error).__name__}: {error}"
                    row["seconds"] = round(time.monotonic() - start, 3)
                    records.write(json.dumps(row, ensure_ascii=False) + "\n")
                    records.flush()
                    print(skill, pair["id"], condition, row.get("finish", "error"), flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("freeze")
    generate = commands.add_parser("infer")
    generate.add_argument("--frozen-commit", required=True)
    generate.add_argument("--output", type=Path, required=True)
    generate.add_argument("--port", type=int, default=18437)
    args = parser.parse_args()
    if args.command == "freeze":
        freeze()
    else:
        infer(args)


if __name__ == "__main__":
    main()
