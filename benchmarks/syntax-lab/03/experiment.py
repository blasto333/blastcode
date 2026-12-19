"""Freeze and run session 03 against the local model only."""

import argparse
from collections import Counter
import hashlib
import http.client
import json
from pathlib import Path
import re
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
DATA = HERE.parent.parent / "open-model"
PLAN = HERE / "protocol.json"
BRANCH = "codex/syntax-03"
SNAPSHOT = "900e0cbce6f309ec62406faf692cfc38e03b9f2a"
SHARED_PROTOCOL = "56f31debff0de19be12265c1f33cfac3e9c2ea23"
MODEL = "qwen2.5-coder-1.5b-instruct"
KEYWORDS = ("fn", "function")
SUITES = {
    "reading": "fresh-reading-v2/reading.json",
    "writing": "fresh-writing-v2/tasks.json",
    "repair": "focus-writing.json",
}
CONTEXTS = {
    "reading": "contexts/reading.txt",
    "writing": "contexts/short-v3.txt",
    "repair": "contexts/short-v3.txt",
}
BUDGETS = {"reading": 64, "writing": 384, "repair": 384}

sys.path.insert(0, str(HERE))
sys.path.insert(1, str(DATA))
from adapter import translate
from generate import reading_prompt, writing_prompt
from repair_cases import load_repair_rows, repair_case


def encode(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()


def sha256(value):
    return hashlib.sha256(value.encode() if isinstance(value, str) else value).hexdigest()


def read_json(path):
    return json.loads(path.read_bytes())


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


def spelling(source, keyword):
    variant = translate(source, from_keyword="fn", to_keyword=keyword)
    if translate(variant, from_keyword=keyword, to_keyword="fn") != source:
        raise ValueError("Declaration spelling did not round trip")
    opposite = KEYWORDS[1 - KEYWORDS.index(keyword)]
    try:
        translate(variant, from_keyword=opposite, to_keyword=opposite)
    except ValueError:
        return variant
    raise ValueError("Opposite condition accepted the program")


def context(skill, keyword):
    content = (DATA / CONTEXTS[skill]).read_text(encoding="utf-8")
    if skill == "reading":
        pattern = r"(?ms)^fn main\(.*?^}\n"

        def transform(match):
            return spelling(match[0], keyword)
    else:
        test_line = "\ntest cost(2) == 6\n"
        if content.count(test_line) != 1:
            raise ValueError("Expected one illustrative test to omit from both inputs")
        content = content.replace(test_line, "", 1)
        pattern = r"(?ms)(^```blasto\n)(.*?)(^```$)"

        def transform(match):
            return match[1] + spelling(match[2], keyword) + match[3]
    result, count = re.subn(pattern, transform, content)
    if count != 2:
        raise ValueError("Unexpected number of context examples")
    return result


def request(skill, row, keyword):
    if skill == "reading":
        prompt = reading_prompt(spelling(row["source"], keyword), row["args"])
    elif skill == "writing":
        prompt = writing_prompt(row)
    else:
        prompt = repair_case(row, keyword).prompt
    return {
        "model": MODEL, "temperature": 0, "seed": 42, "max_tokens": BUDGETS[skill],
        "messages": [
            {"role": "system", "content": context(skill, keyword)},
            {"role": "user", "content": prompt},
        ],
    }


def cases_for(skill, row):
    return [[row["args"], row["expected"]]] if skill == "reading" else row["cases"]


def frozen_plan():
    files = sorted([*DATA.glob("*train.json"), *DATA.glob("training-v2/helpers/*.json"),
                    *DATA.glob("training-v2/loops/*train.json")])
    training = [row for path in files for row in read_json(path)]
    if len(files) != 9 or len(training) != 496:
        raise ValueError(f"Unexpected training corpus: {len(files)} files, {len(training)} rows")
    sources = {row["source"].strip() for row in training}
    prompts = {row["task"].strip() for row in training}
    training_ids = {row["id"] for row in training}
    suites = {}
    for skill, suite in SUITES.items():
        rows = load_repair_rows(DATA) if skill == "repair" else read_json(DATA / suite)
        groups = Counter(row["group"] for row in rows)
        if len(groups) != 4 or set(groups.values()) != {8} or len({r["id"] for r in rows}) != 32:
            raise ValueError(f"Unexpected exercises in {suite}")
        exercises = []
        for row in rows:
            source = row["source"].strip()
            task = row.get("task", "").strip()
            if row["id"] in training_ids or source in sources or (task and task in prompts):
                raise ValueError(f"Duplicate exercise {suite}:{row['id']}")
            sources.add(source)
            if task:
                prompts.add(task)
            cases = cases_for(skill, row)
            count = 1 if skill == "reading" else 5
            if len(cases) != count or len({tuple(args) for args, _ in cases}) != count:
                raise ValueError(f"Unexpected saved cases for {row['id']}")
            for keyword in KEYWORDS:
                spelling(row["source"], keyword)
            item = {
                "id": row["id"], "family": row["group"],
                "reference_sha256": sha256(row["source"]),
                "case_sha256": sha256(encode(cases)), "saved_cases": count,
                "row_sha256": sha256(encode(row)),
                "request_sha256": {
                    kw: sha256(encode(request(skill, row, kw))) for kw in KEYWORDS
                },
            }
            if skill == "repair":
                baseline, alternative = (repair_case(row, kw) for kw in KEYWORDS)
                if baseline.line != alternative.line or spelling(baseline.broken, "function") != alternative.broken:
                    raise ValueError(f"Paired repair mismatch for {row['id']}")
                item["damage_line"] = baseline.line
            exercises.append(item)
        suites[skill] = {
            "path": suite, "sha256": sha256((DATA / suite).read_bytes()),
            "families": groups, "exercises": exercises,
        }
    return {
        "session": 3, "branch": BRANCH, "shared_protocol_commit": SHARED_PROTOCOL,
        "shared_protocol_path": "benchmarks/syntax-lab/README.md",
        "branch_base": SNAPSHOT, "compiler_data_commit": SNAPSHOT,
        "conditions": list(KEYWORDS),
        "factor": "Change only top-level fn declaration tokens to function and back.",
        "prediction": "If function helps, keyword errors should fall without more unrelated JavaScript.",
        "training_exclusions": {
            "rows_checked": len(training), "keys": ["id", "trimmed source", "trimmed task"],
            "files": {str(path.relative_to(DATA)): sha256(path.read_bytes()) for path in files},
        },
        "suites": suites,
        "context_sources": {
            skill: {
                "path": file, "sha256": sha256((DATA / file).read_bytes()),
                "rendered_sha256": {kw: sha256(context(skill, kw)) for kw in KEYWORDS},
            }
            for skill, file in CONTEXTS.items()
        },
        "requests": {
            "encoding": "UTF-8 canonical JSON with sorted keys and compact separators",
            "model": MODEL,
            "weights_revision": "f86cb2c1fa58255f8052cc32aeede1b7482d4361",
            "weights_sha256": "cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046",
            "llama_cpp": "b8076",
            "llama_archive_sha256": "76ea35f22639c3bdf4524f0e1248d6bad0b2e758c0f898bc29611b9bdcc73e44",
            "address": "127.0.0.1:18437", "context_tokens": 4096,
            "threads": 4, "parallel_slots": 1, "gpu_layers": 0, "adapter": None,
            "seed": 42, "temperature": 0, "max_completion_tokens": BUDGETS,
            "order": "Suite file order. Alternate the first arm across consecutive cases.",
            "history": "None. Each request has the existing matched context and one user message.",
            "tests": "Omit the single illustrative test from short-v3 in both conditions. Hold saved cases offline.",
        },
        "scoring": {
            "reading": "Exact output, allowing one final LF. No other normalization.",
            "writing": "Count both-target builds and first complete success separately. Require all saved outputs, the requested main signature, and required pure helper signature and actual use or loop behavior. Report at most one round of compiler-only suggested edits separately. No model retry.",
            "repair": "One complete-file reply to the same fixed diagnostic and corrupt callee. Preserve every line outside the damaged line and all saved tests. Require native and WASI builds and correct output on every saved input. Count exact restored code separately, normalizing at most one final LF.",
            "source_transport": "Record raw replies. For writing and repair, allow a single outer Markdown code fence as transport and report those separately. Preserve the contents.",
            "safety": "Inspect every program reply before compilation. Reject ambiguous dialect, unsafe or out-of-scope code. Evaluate only approved hashes in disposable offline resource-limited containers with no checkout, credentials, or persistent writable mounts.",
            "javascript": "Record concrete unrelated JavaScript constructs per answer and named categories, excluding the declaration spelling under test and separating shared non-Blasto syntax. Inspect misses manually.",
            "reporting": "Retain failures and unfinished responses in the denominator. Report skill and family counts, paired gains, losses and regressions, and tokens per success. State exact-binomial paired uncertainty and related-family limits.",
        },
        "decision": {
            "keep": "No material advantage with adequate paired evidence, or alternative harms safety or task success.",
            "advance": "Alternative reaches 26/32 reading and 26/32 writing with at most one compiler correction, has a net gain of at least four on reading or first complete writing, and loses no aggregate success on the other skill or safe repair. No new safety regression or increased JavaScript drift. Advance only for independent confirmation.",
            "defer": "Insufficient paired evidence or a prerequisite prevents meaningful measurement.",
            "confirmation": "The public pools are exploratory. Confirmation requires disjoint previously unseen families before compiler adoption, outside this session if none is available.",
        },
    }


def verify_frozen():
    if git("branch", "--show-current").decode().strip() != BRANCH:
        raise ValueError(f"Run from {BRANCH}")
    if read_json(PLAN) != frozen_plan():
        raise ValueError("Protocol differs from the frozen data, requests or scoring")
    for name in ("experiment.py", "adapter.py", "repair_cases.py", "protocol.json", "score.py", "validate.py"):
        file = HERE / name
        relative = file.relative_to(ROOT).as_posix()
        if git("show", f"HEAD:{relative}") != file.read_bytes():
            raise ValueError(f"Commit the frozen implementation before inference: {relative}")


def completion(payload):
    connection = http.client.HTTPConnection("127.0.0.1", 18437, timeout=240)
    start = time.monotonic()
    try:
        connection.request("POST", "/v1/chat/completions", encode(payload),
                           {"Content-Type": "application/json"})
        reply = connection.getresponse()
        if reply.status != 200:
            raise ValueError(f"Local completion returned HTTP {reply.status}")
        result = json.loads(reply.read(1024 * 1024))
    finally:
        connection.close()
    choice = result["choices"][0]
    return {
        "text": choice["message"]["content"], "usage": result["usage"],
        "finish_reason": choice["finish_reason"], "seconds": round(time.monotonic() - start, 3),
    }


def infer(skill, output):
    verify_frozen()
    output.mkdir(parents=True, exist_ok=True)
    commit = git("rev-parse", "HEAD").decode().strip()
    plan_hash = sha256(PLAN.read_bytes())
    for index, row in enumerate(read_json(DATA / SUITES[skill])):
        order = KEYWORDS if index % 2 == 0 else reversed(KEYWORDS)
        for keyword in order:
            path = output / f"{skill}-{row['id']}-{keyword}.json"
            attempt = path.with_suffix(".attempt")
            if attempt.exists():
                if not path.exists():
                    print(f"Attempt interrupted, retaining {attempt.name} without retry", flush=True)
                continue
            payload = request(skill, row, keyword)
            record = {
                "skill": skill, "id": row["id"], "family": row["group"],
                "condition": keyword, "request_sha256": sha256(encode(payload)),
                "protocol_sha256": plan_hash, "inference_commit": commit,
            }
            with attempt.open("x", encoding="utf-8") as file:
                file.write(json.dumps(record) + "\n")
            try:
                record.update(completion(payload))
            except (OSError, ValueError, KeyError, http.client.HTTPException) as error:
                record["error"] = str(error)
            partial = path.with_suffix(".partial")
            partial.write_bytes(encode(record) + b"\n")
            partial.replace(path)
            print(skill, row["id"], keyword, record.get("finish_reason", "error"), flush=True)
            if "error" in record:
                raise RuntimeError("Local inference interrupted. Attempt recorded without retry.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("freeze")
    commands.add_parser("verify")
    run = commands.add_parser("infer")
    run.add_argument("--skill", required=True, choices=SUITES)
    run.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    if args.command == "freeze":
        plan = frozen_plan()
        with PLAN.open("x", encoding="utf-8") as file:
            json.dump(plan, file, ensure_ascii=False, indent=2, sort_keys=True)
            file.write("\n")
    elif args.command == "verify":
        verify_frozen()
    else:
        infer(args.skill, args.out)


if __name__ == "__main__":
    main()
