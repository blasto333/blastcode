"""Freeze matched prompts and capture one independent local answer per arm."""

import argparse
import hashlib
import http.client
import json
from pathlib import Path
import re
import time

from dialect import to_receiver


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
OPEN_MODEL = ROOT / "benchmarks/open-model"
MODEL = "qwen2.5-coder-1.5b-instruct"
ARMS = ("namespace", "receiver")
SKILLS = ("reading", "writing", "repair")
PORT = 18437
ANSWER_BUDGET = {"reading": 64, "writing": 384, "repair": 384}
WRITING_CONTEXT = OPEN_MODEL / "contexts/text-v2.txt"
READING_CONTEXT = OPEN_MODEL / "contexts/reading.txt"
PROMPT_ONLY_WRITING_PROSE = {
    "Functions return a value. Nest calls. Use only these text functions with ordinary arguments.":
        "Functions return a value. Chain calls. Use only these text operations with a receiver and ordinary arguments.",
    "Use == for equality. Use functions like text.lower(name). There are no object methods.":
        "Use == for equality. Use calls like name.lower(). Only the listed text operations use this receiver spelling.",
}


def digest(data):
    return hashlib.sha256(data if isinstance(data, bytes) else data.encode()).hexdigest()


def stable_json(value):
    return json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",", ":"))


def adapted_writing_context():
    original = WRITING_CONTEXT.read_text()
    pieces = original.split("```")
    for index in range(1, len(pieces), 2):
        language, newline, example = pieces[index].partition("\n")
        if language != "blasto" or not newline:
            raise ValueError("Unexpected sample fence in the existing text context")
        pieces[index] = language + newline + to_receiver(example)
    for index in range(0, len(pieces), 2):
        prose = pieces[index]
        # Adapt only call spellings on the existing short reference lines.
        prose = re.sub(r"\btext\.\w+\(\[[^\n]*?\]\)|\btext\.\w+\([^()\n]*\)",
                       lambda match: to_receiver(match[0]), prose)
        for old, new in PROMPT_ONLY_WRITING_PROSE.items():
            # The final sentence's call was already transformed above.
            old = old.replace("text.lower(name)", "name.lower()")
            prose = prose.replace(old, new)
        pieces[index] = prose
    return "```".join(pieces)


def context(skill, arm):
    if skill == "reading":
        prompt = READING_CONTEXT.read_text()
        if arm == "namespace":
            return prompt
        return (prompt.replace("text.join combines", "A list's .join() combines")
                .replace("text.upper and text.lower change case.", ".upper() and .lower() change case.")
                .replace("text.upper(animal)", to_receiver("text.upper(animal)")))
    if arm == "namespace":
        return WRITING_CONTEXT.read_text()
    return adapted_writing_context()


def source_for(source, arm):
    return source if arm == "namespace" else to_receiver(source)


def repair_program(case, arm):
    clean = source_for(case["source"], arm)
    mutation = case["mutation"]
    matches = list(re.finditer(r"\.\s*(" + re.escape(mutation["op"]) + r")\s*\(", clean))
    if len(matches) != 1 or mutation["call_index"] != 0:
        raise ValueError(f"Repair must identify one operation in {case['id']} ({arm})")
    start, end = matches[0].span(1)
    replacement = mutation["replacement"]
    damaged = clean[:start] + replacement + clean[end:]
    return clean, damaged, [start, start + len(replacement)]


def task_prompt(case, arm):
    task = case["task"]
    if arm == "receiver" and re.search(r"\btext\.\w+", task):
        raise ValueError(f"Task names a namespace operation explicitly: {case['id']}")
    return task


def user_prompt(skill, arm, case):
    if skill == "reading":
        source = source_for(case["source"], arm)
        source = source.rstrip("\n")
        signature = re.search(r"\bfn main\(([^)]*)\)", source)
        if signature is None:
            raise ValueError(f"Missing main signature in {case['id']}")
        fields = signature[1].split(",") if signature[1].strip() else []
        bindings = []
        for field, value in zip(fields, case["args"], strict=True):
            name, kind = field.split(":", 1)
            literal = json.dumps(value, ensure_ascii=False) if kind.strip() == "str" else value
            bindings.append(f"{name.strip()} = {literal}")
        return source + "\n" + "\n".join(bindings) + "\nOutput:"
    if skill == "writing":
        return ("Write a complete Blasto program in a single .blasto file. Return only source code, "
                "without Markdown or explanation. " + task_prompt(case, arm))
    _, damaged, _ = repair_program(case, arm)
    return ("The following Blasto program was written for this request.\n"
            + task_prompt(case, arm)
            + "\nReplace only the missing_text_operation identifier with the correct operation name. "
              "Leave every other character alone. Return the entire source without Markdown or explanation.\n\n"
            + damaged)


def requests(cases):
    contexts = {(skill, arm): context(skill, arm) for skill in SKILLS for arm in ARMS}
    for skill in SKILLS:
        for index, case in enumerate(cases[skill]):
            order = ARMS if index % 2 == 0 else tuple(reversed(ARMS))
            for arm in order:
                request = {
                    "model": MODEL,
                    "seed": 42,
                    "temperature": 0,
                    "max_tokens": ANSWER_BUDGET[skill],
                    "cache_prompt": False,
                    "messages": [
                        {"role": "system", "content": contexts[skill, arm]},
                        {"role": "user", "content": user_prompt(skill, arm, case)},
                    ],
                }
                yield skill, case, arm, request


def request_index(cases):
    return [
        {"skill": skill, "id": case["id"], "condition": arm, "sha256": digest(stable_json(payload))}
        for skill, case, arm, payload in requests(cases)
    ]


def local_post(route, payload):
    connection = http.client.HTTPConnection("127.0.0.1", PORT, timeout=240)
    try:
        connection.request("POST", route, stable_json(payload).encode(), {"Content-Type": "application/json"})
        response = connection.getresponse()
        if response.status != 200:
            raise RuntimeError(f"Local server returned HTTP {response.status} on {route}")
        return json.loads(response.read(2 * 1024 * 1024))
    finally:
        connection.close()


def verify_freeze(protocol, cases_path, cases):
    if digest(cases_path.read_bytes()) != protocol["cases_sha256"]:
        raise ValueError("Cases differ from the frozen plan")
    if request_index(cases) != protocol["requests"]:
        raise ValueError("Requests differ from the frozen plan")


def preflight(cases):
    lengths = {skill: {} for skill in SKILLS}
    for skill, case, arm, payload in requests(cases):
        rendered = local_post("/apply-template", {"messages": payload["messages"]})["prompt"]
        count = len(local_post("/tokenize", {"content": rendered, "parse_special": True})["tokens"])
        if count + ANSWER_BUDGET[skill] > 4096:
            raise ValueError(f"Context limit for {skill}/{case['id']}/{arm}")
        lengths[skill].setdefault(arm, []).append(count)
    return {skill: {arm: {"min": min(values), "max": max(values), "total": sum(values)}
                    for arm, values in arms.items()} for skill, arms in lengths.items()}


def store_record(path, record):
    temp = path.with_suffix(".tmp")
    temp.write_text(stable_json(record) + "\n", encoding="utf-8")
    temp.replace(path)


def capture(cases, out, selected_skill):
    out.mkdir(parents=True, exist_ok=True)
    for skill, case, arm, payload in requests(cases):
        if selected_skill and skill != selected_skill:
            continue
        path = out / f"{skill}--{case['id']}--{arm}.json"
        record = {"skill": skill, "id": case["id"], "family": case["family"], "condition": arm,
                  "request_sha256": digest(stable_json(payload)), "text": None, "finish": "interrupted",
                  "prompt_tokens": None, "completion_tokens": None}
        try:
            # A lost reply is an unfinished answer. Reserve the attempt before sending it.
            with path.open("x", encoding="utf-8") as handle:
                handle.write(stable_json(record) + "\n")
        except FileExistsError:
            old = json.loads(path.read_text())
            if old["request_sha256"] != record["request_sha256"]:
                raise ValueError(f"Existing answer from a different request: {path}")
            continue
        start = time.monotonic()
        try:
            result = local_post("/v1/chat/completions", payload)
            choice, = result["choices"]
            record.update(text=choice["message"]["content"], finish=choice["finish_reason"],
                          prompt_tokens=result["usage"]["prompt_tokens"],
                          completion_tokens=result["usage"]["completion_tokens"])
        except (OSError, RuntimeError, ValueError, KeyError, http.client.HTTPException) as error:
            record.update(finish="transport_error", error=str(error))
            store_record(path, record)
            raise
        record["seconds"] = round(time.monotonic() - start, 3)
        store_record(path, record)
        print(skill, case["id"], arm, record["finish"], record["completion_tokens"], flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    subcommands = parser.add_subparsers(dest="command", required=True)
    subcommands.add_parser("index", help="Print ordered hashes of all model requests without sending them")
    subcommands.add_parser("preflight", help="Check rendered prompt length using local tokenization only")
    collect = subcommands.add_parser("capture", help="Send frozen requests to the local server")
    collect.add_argument("--out", type=Path, required=True)
    collect.add_argument("--skill", choices=SKILLS)
    args = parser.parse_args()
    cases_path = HERE / "cases.json"
    cases = json.loads(cases_path.read_text())
    if args.command == "index":
        print(json.dumps(request_index(cases), indent=2))
        return
    verify_freeze(json.loads((HERE / "protocol.json").read_text()), cases_path, cases)
    if args.command == "preflight":
        print(json.dumps(preflight(cases), indent=2))
    else:
        capture(cases, args.out, args.skill)


if __name__ == "__main__":
    main()
