"""Freeze or verify session 07. Inference is an explicit, local-only operation."""
import argparse
import hashlib
import http.client
import json
from pathlib import Path
import re
import sys
import time

HERE = Path(__file__).resolve().parent
BENCH = HERE.parents[1] / "open-model"
sys.path.insert(0, str(HERE))
from endings import lower, render
from select_cases import TRAINING, select

BASE = "900e0cbce6f309ec62406faf692cfc38e03b9f2a"
SHARED = "56f31debff0de19be12265c1f33cfac3e9c2ea23"
ARMS = ("semicolon", "newline")
SKILLS = ("reading", "writing", "repair")
PRIMARY = "qwen2.5-coder-1.5b-instruct"
REPEAT = "smollm2-1.7b-instruct"
BUDGET = {"reading": 64, "writing": 384, "repair": 384}
PLAN = HERE / "protocol.json"


def encode(obj):
    return json.dumps(obj, sort_keys=True, ensure_ascii=False, separators=(",", ":"))


def digest(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def context(skill, arm):
    # Excerpts of the existing contexts. Omit the inline test and example outputs.
    reading = skill == "reading"
    filename = "reading.txt" if reading else "short-v3.txt"
    base = (BENCH / "contexts" / filename).read_text()
    if reading:
        def example(match):
            return render(match[0], arm)
        return re.sub(r"^fn main\(.*?^\}", example, base, flags=re.M | re.S)
    intro = base.split("```blasto", 1)[0]
    first, second = re.findall(r"```blasto\n(.*?)```", base, re.S)
    intro = intro.replace("Use a semicolon after each print except the last. ", "")
    first = first.replace("\ntest cost(2) == 6\n", "")
    rule = ("End let, assignment, break, continue and nonfinal print statements with a semicolon."
            if arm == "semicolon" else
            "End let, assignment, break, continue and nonfinal print statements with a newline and no semicolon.")
    return (intro + "Use one statement per line. Put each block opening on its header line "
            "and each closing brace on its own line (or before else). " + rule +
            " Leave a print just before } and a helper result bare. No tests.\n\n" +
            "\n\n".join("```blasto\n" + render(code, arm) + "```" for code in (first, second)))


def user_prompt(row, arm):
    if row["skill"] == "writing":
        return ("Write a complete Blasto program in a single .blasto file. Return only source code, "
                "without Markdown or explanation. " + row["task"])
    source = render(row["source"], arm)
    if row["skill"] == "repair":
        lines = source.splitlines(keepends=True)
        damaged = row["line"] - 1
        lines[damaged] = re.match(r"[ \t]*", lines[damaged])[0] + "???\n"
        return ("Repair one missing statement in this Blasto program. Return only the replacement "
                "line for ???, including indentation and the required ending. No Markdown, explanation "
                "or changes to other lines.\nTask: " + row["task"] + "\n\n" + "".join(lines))
    # Same named input format as open-model/generate.py:bound_prompt.
    fields = source.split("fn main(", 1)[1].split(")", 1)[0].strip()
    bindings = []
    for param, value in zip(fields.split(",") if fields else [], row["cases"][0][0], strict=True):
        name, ty = param.split(":")
        literal = json.dumps(value, ensure_ascii=False) if ty.strip() == "str" else value
        bindings.append(f"{name.strip()} = {literal}")
    return source.rstrip() + "\n" + "\n".join(bindings) + "\nOutput:"


def request(plan, row, arm, model=PRIMARY):
    skill = row["skill"]
    return {"model": model, "seed": 42, "temperature": 0, "max_tokens": BUDGET[skill],
            "messages": [{"role": "system", "content": plan["system"][skill][arm]},
                         {"role": "user", "content": row["user"][arm]}]}


def verify_pair(source):
    pair = [render(source, arm) for arm in ARMS]
    canonical = [lower(code, arm) for code, arm in zip(pair, ARMS)]
    if canonical[0] != canonical[1] or pair[0] == pair[1]:
        raise ValueError("Not an equivalent, exposed pair")
    for code, other in zip(pair, reversed(ARMS)):
        try:
            lower(code, other)
        except ValueError:
            continue
        raise ValueError("Accepted cross-arm source")
    return canonical[0]


def build_plan():
    rows, excluded = select()
    plan = {
        "shared_protocol": SHARED, "compiler_and_data": BASE, "branch": "codex/syntax-07",
        "base": "main", "session": "07", "arms": ARMS,
        "runtime": {"llama.cpp": "b8076", "archive_sha256":
                    "76ea35f22639c3bdf4524f0e1248d6bad0b2e758c0f898bc29611b9bdcc73e44",
                    "cpu_threads": 4, "slots": 1, "context": 4096, "gpu_layers": 0,
                    "primary": PRIMARY, "gguf_sha256":
                    "cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046",
                    "repeat": REPEAT, "repeat_gguf_sha256":
                    "decd2598bc2c8ed08c19adc3c8fdd461ee19ed5708679d1c54ef54a5a30d4f33",
                    "temperature": 0, "seed": 42, "max_tokens": BUDGET, "attempts": 1,
                    "adapter": None, "order": "reading, writing, repair. Alternate first arm by skill, grouped by arm."},
        "system": {s: {a: context(s, a) for a in ARMS} for s in SKILLS},
        "scoring": {
            "selection": "Public evaluation tasks with at least one required delimiter. See select_cases.py and exclusions. Group related families within skill.",
            "subset": "One physical line per simple statement. Both arms show bare prints before closing braces. Stock permits the optional final print semicolon. Newline rejects statement semicolons. Helper results stay bare. No test declarations or multiline expressions.",
            "reading": "Raw UTF-8 output, permitting one optional final LF. No trimming, fence removal or correction.",
            "code": "Remove at most one enclosing Markdown code fence as in open-model/score.py. Reject unsafe, unreviewed, out-of-subset, unfinished, failed and missing answers. All remain in denominators.",
            "writing": "First reply only. No compiler corrections or model retries. Count successful builds on BOTH targets separately from complete tasks. Check main types and order, explicitly required names, helper signatures, use and requested loop behavior by inspection. All saved cases must exit zero with exact stdout plus LF on native Linux and WASI.",
            "repair": "Replace the first required statement with ??? at identical coordinates. Only one replacement line, allowing a single terminal LF. Keep all other bytes and all external cases fixed. Require a valid statement, unchanged checks and author choices, same structure and behavior criteria as writing. Reject unsafe edits and extra lines. Report exact full restoration after extraction independently.",
            "errors": "Count absent required semicolons in stock and absent physical breaks between joined statements in newline. Also count recognized same-line statement joins in both arms and unexpected semicolons. These categories can overlap. Inspect proposals including rejected code.",
            "measurement": "Aggregate by skill and arm. List gains and losses vs semicolon, shared wins and failures, exact two-sided paired sign test on discordances, tokens from all replies per complete success. Family dependence limits inference.",
            "decision": "Defer if comparisons are incomplete, equivalence or safety cannot be verified, or any target disagrees. Advance candidate only if newline reaches 26/32 each reading and writing, no net decline on any skill and at least one net gain of 3 or more. Only then repeat once using the pinned second model with identical tasks, prompts and budgets, reported separately. Advance for independent confirmation if direction holds on repeat without declines. Otherwise keep current spelling. A repeat with the same families is not unseen confirmation."
        },
        "data_sha256": {path: hashlib.sha256((BENCH / path).read_bytes()).hexdigest()
                        for path in sorted({r["suite"] for r in rows} | set(TRAINING) |
                                           {"contexts/reading.txt", "contexts/short-v3.txt"})},
        "exclusions": excluded, "tasks": [],
    }
    for skill in SKILLS:
        chosen = [r for r in rows if r["skill"] == skill]
        if len(chosen) != 32 or len({r["id"] for r in chosen}) != 32:
            raise ValueError(skill)
        for row in chosen:
            canonical = verify_pair(row["source"])
            task = {k: v for k, v in row.items() if k not in ("source", "task")}
            task["source_sha256"] = digest(row["source"])
            task["canonical_sha256"] = digest(canonical)
            task["user"] = {a: user_prompt(row, a) for a in ARMS}
            if skill == "repair":
                n = row["line"] - 1
                if render(row["source"], "semicolon").splitlines()[n] == render(row["source"], "newline").splitlines()[n]:
                    raise ValueError("No ending contrast at damaged line")
            task["request_sha256"] = {a: digest(encode(request(plan, task, a))) for a in ARMS}
            plan["tasks"].append(task)
    return plan


def document(data):
    # Keep each exercise and exclusion on one line for reviewable diffs.
    header = {k: v for k, v in data.items() if k not in ("exclusions", "tasks")}
    lines = [json.dumps(header, ensure_ascii=False, indent=2)[:-2]]
    for field in ("exclusions", "tasks"):
        items = ",\n".join("    " + encode(item) for item in data[field])
        lines.append(f'  "{field}": [\n{items}\n  ]')
    return ",\n".join(lines) + "\n}\n"


def frozen():
    plan = json.loads(PLAN.read_text())
    if encode(build_plan()) != encode(plan):
        raise ValueError("Inputs or prompts changed since freeze")
    return plan


def run(plan, out, model):
    # Record a reservation before every call. Interrupted calls cannot be retried.
    out.mkdir(parents=True, exist_ok=True)
    for i, skill in enumerate(SKILLS):
        for arm in ARMS[::(-1)**i]:
            for row in plan["tasks"]:
                if row["skill"] != skill:
                    continue
                key = f"{skill}-{arm}-{row['id']}"
                path = out / (key + ".json")
                if path.exists():
                    continue
                body = encode(request(plan, row, arm, model))
                record = {"skill": skill, "arm": arm, "id": row["id"], "model": model,
                          "request_sha256": digest(body)}
                with path.open("x") as f:
                    f.write(encode(record) + "\n")
                conn = http.client.HTTPConnection("127.0.0.1", 18437, timeout=240)
                start = time.monotonic()
                try:
                    conn.request("POST", "/v1/chat/completions", body.encode(), {"Content-Type": "application/json"})
                    response = conn.getresponse()
                    if response.status != 200:
                        raise RuntimeError(response.status)
                    payload = json.loads(response.read(1 << 20))
                    answer = payload["choices"][0]
                    record.update(usage=payload["usage"], finish=answer["finish_reason"],
                                  text=answer["message"]["content"], seconds=round(time.monotonic() - start, 3))
                finally:
                    conn.close()
                path.write_text(encode(record) + "\n")
                print(key, record["finish"], record["usage"]["completion_tokens"], flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["freeze", "verify", "infer"])
    parser.add_argument("--out", type=Path)
    parser.add_argument("--model", choices=[PRIMARY, REPEAT], default=PRIMARY)
    args = parser.parse_args()
    if args.action == "freeze":
        data = build_plan()
        with PLAN.open("x") as f:
            f.write(document(data))
    plan = frozen()
    print(len(plan["tasks"]), "pairs, protocol SHA-256", digest(PLAN.read_text()), flush=True)
    if args.action == "infer":
        if not args.out:
            parser.error("Specify a fresh directory per model")
        run(plan, args.out, args.model)
