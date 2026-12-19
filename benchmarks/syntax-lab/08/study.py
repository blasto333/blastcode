"""Construct and verify the session 08 plan. No model calls here."""
import hashlib
import json
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
DATA = HERE.parents[1] / "open-model"
sys.path.insert(0, str(HERE))
from conditions import convert, spans

sys.path.append(str(DATA))
from generate import bound_prompt, writing_prompt

ARMS = ("bare", "paren")
PRIMARY = {
    "read": ["fresh-reading-v2/reading.json", "mixed-reading.json", "compose-reading.json"],
    "write": ["fresh-writing-v2/tasks.json", "header-writing.json", "mixed-writing.json"],
}
REPEAT = {
    "read": ["blind-reading.json", "cards-reading.json", "labels-reading.json", "reading.json"],
    "write": ["blind-writing.json", "cards-writing.json", "labels-writing.json", "paired-writing.json"],
}
MODEL = "qwen2.5-coder-1.5b-instruct"
LIMIT = {"read": 64, "write": 384, "repair": 64}
MARKER = "[MISSING]"
PLAN = HERE / "protocol.json"


def digest(value):
    if isinstance(value, Path):
        data = value.read_bytes()
    elif isinstance(value, str):
        data = value.encode()
    else:
        data = json.dumps(value, ensure_ascii=False, sort_keys=True).encode()
    return hashlib.sha256(data).hexdigest()


def damage(task, arm):
    """Existing references use one space after 'if'. Remove just the last header."""
    source = convert(task["source"], "bare", arm)
    left, right = spans(source, arm)[-1]
    start, end = left - len("if ") - (arm == "paren"), right + (arm == "paren")
    header = source[start:end]
    if not header.startswith("if ") or not source[end:].startswith(" {") or MARKER in source:
        raise ValueError("unexpected fixture layout")
    return source[:start], header, source[end:]


def request(task, skill, arm):
    example = {"bare": "if ready", "paren": "if (ready)"}[arm]
    if skill == "read":
        system = (DATA / "contexts/reading.txt").read_text()
        prompt = bound_prompt(convert(task["source"], "bare", arm), task["args"])
    elif skill == "write":
        guide = (DATA / "contexts/focus-write.txt").read_text()
        if guide.count("if ready {") != 1:
            raise ValueError("unexpected example")
        system = guide.replace("if ready {", example + " {")
        prompt = writing_prompt(task) + "\nUse at least one if. Format every condition like " + example + " { ... }."
    else:
        before, _, after = damage(task, arm)
        system = ("Repair one Blasto condition. Return only the replacement for [MISSING], "
                  "starting with if and ending before the opening brace. "
                  "No braces, explanation or Markdown. Example: " + example)
        prompt = task["task"] + "\n\n" + before + MARKER + after
    return dict(model=MODEL, seed=42, temperature=0, max_tokens=LIMIT[skill],
                messages=[dict(role="system", content=system), dict(role="user", content=prompt)])


def exercises(stage):
    for kind, paths in (PRIMARY if stage == "primary" else REPEAT).items():
        for path in paths:
            for task in json.loads((DATA / path).read_bytes()):
                if stage == "repeat" and not re.search(
                        r"\bif\s+!?text\.(starts_with|ends_with|contains)\(", task["source"]):
                    continue
                if "if " in task["source"] and "if let " not in task["source"] and spans(task["source"], "bare"):
                    yield kind, path, task


def pairs(stage):
    rows = list(exercises(stage))
    for skill in LIMIT:
        for kind, path, task in rows:
            if kind == ("read" if skill == "read" else "write"):
                yield skill, path.removesuffix(".json") + "/" + task["id"], task


def requests(stage):
    for index, (skill, name, task) in enumerate(pairs(stage)):
        for arm in (ARMS if index % 2 == 0 else reversed(ARMS)):
            yield (skill, name, arm), request(task, skill, arm)


def manifest(stage, sources, tasks):
    selected = []
    for kind, path, task in exercises(stage):
        original = task["source"]
        other = convert(original, "bare", "paren")
        if convert(other, "paren", "bare") != original:
            raise ValueError("source changed beyond the wrapper")
        if original.strip() in sources or (kind == "write" and task["task"].strip() in tasks):
            raise ValueError("reused training or evaluation row")
        sources.add(original.strip())
        if kind == "write":
            tasks.add(task["task"].strip())
        family = "text predicates" if stage == "repeat" else task["group"]
        selected.append(dict(path=path, id=task["id"], family="choices" if family == "conditions" else family,
                             skill=kind, sites=len(spans(original, "bare")), source_sha256=digest(original),
                             cases=task["cases"] if kind == "write" else [[task["args"], task["expected"]]]))
    return dict(exercises=selected, ordered_requests_sha256=digest(list(requests(stage))))


def plan():
    train = sorted(DATA.glob("*train.json")) + sorted((DATA / "training-v2").rglob("*.json"))
    rows = [row for path in train for row in json.loads(path.read_bytes())]
    sources = {row["source"].strip() for row in rows}
    tasks = {row["task"].strip() for row in rows}
    files = {path for suites in [PRIMARY, REPEAT] for paths in suites.values() for path in paths}
    files.update(["contexts/reading.txt", "contexts/focus-write.txt", "generate.py"])
    return {
        "session": "08", "shared_protocol": "56f31debff0de19be12265c1f33cfac3e9c2ea23",
        "base_and_compiler": "900e0cbce6f309ec62406faf692cfc38e03b9f2a",
        "branch": "codex/syntax-08", "base_branch": "main",
        "arms": {"bare": "if ready { ... }", "paren": "if (ready) { ... }"},
        "contrast": "Require the indicated outer spelling at every boolean if. Keep inner grouping, operands, operators, braces and both branches unchanged. Validate then build directly with the stock compiler.",
        "model": MODEL, "quantization": "untuned Q4_K_M", "revision": "f86cb2c1fa58255f8052cc32aeede1b7482d4361",
        "gguf_sha256": "cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046",
        "server": "llama.cpp b8076, CPU, -c 4096 -np 1 -t 4 -ngl 0, loopback only",
        "generation": {"temperature": 0, "seed": 42, "max_tokens": LIMIT, "answers_per_arm": 1},
        "prompts": {
            "exact": "study.py request() at freeze. SHA-256 over ordered [(skill, path/id, arm), payload] pairs per stage, UTF-8 JSON sorted keys. Alternate first arm, fresh two-message chat each time.",
            "read": "Existing reading.txt and generate.bound_prompt with named inputs. Only source wrappers vary.",
            "write": "Existing focus-write.txt and generate.writing_prompt plus required if instruction. Only the ready wrappers in example and instruction vary.",
            "repair": "Task and damaged source only. Mask the final if header including keyword and wrapper with [MISSING], including the inner laundry choice. Same ready example, adjusted wrappers. Return just that header.",
        },
        "selection": "All boolean if rows, in file order in PRIMARY. Other primary rows lack a boolean if (including snooze, a checked if let). Repair reuses all writing IDs. Repeat reserved for direct starts_with, ends_with or contains predicates from REPEAT. No score selection.",
        "training_rows_excluded": len(rows),
        "open_model_sha256": {p: digest(DATA / p) for p in sorted(files)},
        "scoring": {
            "all": "Keep failures, wrong dialects and truncations in the denominator. Review before compiling. Bounded offline disposable builds, Linux and wasm32-wasip1. Verify both reference arms against every saved case, exact stdout plus LF and zero exit.",
            "read": "Require stop and exact expected text with zero or one trailing LF. No stripping.",
            "write": "Allow one outer Markdown fence per open-model score.py. Count dialect builds and complete separately. Require at least one if, exact main names/types/order, required helper signature and use in main, explicit purity if the exercise itself requests it, required loop doing the work, passing inline tests and all saved cases. Review actual use.",
            "compiler": "Separately carry first answers forward plus at most one reviewed check --json --suggest edit batch on failed writing builds that pass the spelling gate. Recheck all requirements. No model retries.",
            "repair": "Trim surrounding whitespace only. Permit one header only, no braces, comments or additional statements. Splice into an otherwise byte-identical copy, preserve external tests. Score safe behavior by the writing requirements. Record literal header equality separately.",
            "report": "By skill and stage count paired gains and regressions (paren vs bare), both and neither, family totals, total prompt and answer tokens per success, descriptive 95% Wilson intervals and two-sided exact discordant-pair test. Public, related tasks are exploratory.",
        },
        "decision": {
            "repeat_if": "Run the disjoint text predicate family once only if paren gains net complete first writes, with no net loss on reading, after compiler or safe repair and no safety or reference mismatch.",
            "advance": "Only for independent confirmation if the repeat also meets that direction, both stages have safe parity and primary paren reaches 26/32 read and 26/32 write after at most one compiler pass.",
            "keep": "Keep bare as the default when paren has no net improvement on any primary behavioral endpoint (including ties).",
            "defer": "Mixed, insufficient, blocked or unconfirmed evidence. No production decision or inference about unseen exercises."
        },
        "primary": manifest("primary", sources, tasks),
        "repeat": manifest("repeat", sources, tasks),
    }


def verify():
    if plan() != json.loads(PLAN.read_bytes()):
        raise ValueError("plan, requests or fixtures differ from the freeze")


if __name__ == "__main__":
    if sys.argv[1:] == ["--freeze"]:
        frozen = plan()
        with PLAN.open("x") as stream:
            json.dump(frozen, stream, ensure_ascii=False, indent=2)
            stream.write("\n")
    else:
        verify()
    for stage in ("primary", "repeat"):
        print(stage, len(list(pairs(stage))), "pairs")
