"""Reconstruct the preregistration from the fixed open-model snapshot, offline."""
import hashlib
import json
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
DATA = HERE.parents[1] / "open-model"
ARMS = ("suffix", "prefix")
SUITES = {
    "mixed": ("mixed-reading.json", "mixed-writing.json"),
    "cards": ("cards-reading.json", "cards-writing.json"),
    "focus": ("focus-reading.json", "focus-writing.json"),
    "fresh": ("fresh-reading-v2/reading.json", "fresh-writing-v2/tasks.json"),
}
# Broad operation families in file order. Several exercises reuse a formula.
FAMILIES = {
    "mixed": ("scale format product composition predicate normalize composition choice",
              "weighted predicate division choice choice comparison product normalize"),
    "cards": ("perimeter format comparison composition format division predicate indexing",
              "product offset comparison normalize difference scale normalize choice"),
    "focus": ("perimeter normalize difference normalize scale comparison difference predicate",
              "perimeter weighted format format predicate comparison normalize choice"),
    "fresh": ("format composition indexing composition division normalize composition format",
              "weighted predicate difference normalize format normalize choice format"),
}
PLAN = HERE / "protocol.json"


def sha(text):
    return hashlib.sha256(text.encode()).hexdigest()


def read(path):
    return (DATA / path).read_text(encoding="utf-8")


def cases(row):
    return row["cases"] if "cases" in row else [[row["args"], row["expected"]]]


def variants(source):
    # Only for reviewed corpus rows with single-line headers, never replies.
    pattern = r"^fn (?!main\()([\w.]+\(.*\) -> \w+)(?: !pure)? \{$"
    suffix, n = re.subn(pattern, r"fn \1 !pure {", source, flags=re.M)
    prefix = re.sub(pattern, r"pure fn \1 {", source, flags=re.M)
    if n < 1 or n != len(re.findall("^fn ", source, re.M)) - 1:
        raise ValueError(source)
    return {"suffix": suffix, "prefix": prefix}


def named_inputs(source, args):
    params = source.split("fn main(")[1].split(")")[0].split(", ")
    lines = []
    for param, raw in zip(params, args, strict=True):
        name, kind = param.split(": ")
        value = json.dumps(raw, ensure_ascii=False) if kind == "str" else raw
        lines.append(f"{name} = {value}")
    return source.rstrip() + "\n" + "\n".join(lines) + "\nOutput:"


def prompts(row, skill):
    if skill == "read":
        return {a: named_inputs(s, row["args"]) for a, s in variants(row["source"]).items()}
    if skill == "write":
        return dict.fromkeys(ARMS, row["task"].replace("!pure helper", "pure helper"))
    line = row["source"].splitlines()[0]
    if not line.endswith(" !pure {"):
        raise ValueError(line)
    broken = line.removesuffix(" !pure {") + " {"
    return dict.fromkeys(ARMS, "This Blasto helper lost its purity marker. Restore just that marker. "
                         "Return only the corrected declaration line including the opening brace. "
                         "Keep the name, parameters and result type unchanged.\n" + broken)


def systems():
    write = read("contexts/focus-write.txt")
    repair = write.split("Call each requested helper")[1].split("\n}")[0]
    example = repair.split("```blasto\n")[1].splitlines()[0]
    def pair(text):
        return {"suffix": text, "prefix": text.replace("Mark it !pure.", "Mark it pure.")
                .replace("fn hours(days: u32) -> u32 !pure", "pure fn hours(days: u32) -> u32")}
    return {"read": dict.fromkeys(ARMS, read("contexts/focus.txt")),
            "write": pair(write),
            "repair": pair("Mark it !pure. Example of a marked declaration line:\n" + example)}


def exercises():
    for skill in ("read", "write", "repair"):
        index = int(skill != "read")
        for suite, paths in SUITES.items():
            rows = [r for r in json.loads(read(paths[index])) if r["group"] == "helpers"]
            groups = FAMILIES[suite][index].split()
            for row, family in zip(rows, groups, strict=True):
                yield skill, suite + "/" + row["id"], paths[index], row, family


def freeze():
    training = sorted(DATA.glob("*train.json")) + sorted(DATA.glob("training-v2/*/*.json"))
    train = [r for path in training for r in json.loads(path.read_text())]
    seen = {r[k].strip() for r in train for k in ("source", "task") if r[k]}
    files = {p for pair in SUITES.values() for p in pair}
    files.update(["contexts/focus.txt", "contexts/focus-write.txt"])
    files.update(str(p.relative_to(DATA)) for p in training)
    rows = []
    sources = set()
    for skill, key, path, row, family in exercises():
        if skill != "repair":
            s = row["source"].strip()
            if s in sources or s in seen or row.get("task", "").strip() in seen:
                raise ValueError("duplicate or training overlap " + key)
            sources.add(s)
        rows.append(dict(id=key, skill=skill, file=path, family=family,
                         u32=all(t == "u32" for t in re.findall(r"\) -> (\w+)", row["source"])),
                         source_sha256=sha(row["source"]), expected=cases(row),
                         user=prompts(row, skill)))
    if len(rows) != 96 or len(sources) != 64:
        raise ValueError("expected 32 per skill, repair reuses writing")
    return {
        "session": 12, "shared": "56f31debff0de19be12265c1f33cfac3e9c2ea23",
        "compiler_and_data": "900e0cbce6f309ec62406faf692cfc38e03b9f2a",
        "branch": "codex/syntax-12", "base": "main",
        "arms": {"suffix": "fn cost(n: u32) -> u32 !pure", "prefix": "pure fn cost(n: u32) -> u32"},
        "selection": [
            "All helpers in the four paired eight-helper suites. Exclude every other group, suite, and training row. No prior score filter.",
            "Same 32 writing IDs for repair. Report all helper types and all-u32-result subset. Public, related, exploratory.",
            "Add missing markers to reading helpers for both arms. Preserve bodies, inputs, order, restrictions and outputs. Reject opposite or mixed notation. Normalize only marked declarations to suffix before stock compiler.",
        ],
        "training_rows_excluded": len(train),
        "file_sha256": {p: sha(read(p)) for p in sorted(files)},
        "model": "qwen2.5-coder-1.5b-instruct",
        "gguf_sha256": "cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046",
        "server": "llama.cpp b8076 d61290111, CPU 4 threads, 4096 context, one slot, offline, no adapter or prompt cache",
        "seed": 42, "temperature": 0, "max_tokens": {"read": 64, "write": 384, "repair": 96},
        "order": "File order, alternate first arm starting suffix. One independent chat per arm and case. Send only system[skill][arm] and user[arm]. No retries.",
        "scoring": [
            "Read raw UTF-8 exactly, allowing one optional final LF. No Markdown or whitespace trimming.",
            "For code allow one enclosing Markdown fence and one final LF. Truncations, unsafe, unfinished or invalid answers fail. Review before compiling in bounded disposable isolation offline without credentials.",
            "Check then build each accepted answer on Linux and wasm32-wasip1. Require successful exits, empty stderr and exactly the stored output plus LF on every saved input on both. Count builds separately.",
            "Writing first answer only, zero compiler corrections. Require exactly main and the marked helper with specified typed parameter names/order and result. Its result must supply each requested output on the given arguments, including both calls for mixed/surnames and fresh/birdcall. Audit actual use manually. No loop required or extra tests allowed.",
            "Log absent helper, missing marker on present helper, wrong marking, unused helper and attempted side effects in helpers including print, main calls and I/O. Local updates alone are allowed. Inspect malformed replies too.",
            "Repair only the first line after removing the requested marker. Same broken header. Never send body or tests. One model attempt, no compiler feedback. Allow only marker placement and horizontal whitespace between unchanged tokens. Reject extra lines/edits. Reattach untouched remainder on a copy. Score behavior with contract and protected bytes intact. Also count exact line restoration.",
            "Report paired wins/losses and IDs versus suffix, Wilson 95% intervals, tokens (all prompt + completion per success), target disagreements and exclusions. Keep every attempt in its denominator.",
        ],
        "decision": [
            "Trigger one repeat on local untuned SmolLM2-1.7B-Instruct Q4_K_M (SMOL.md, decd2598bc2c8ed08c19adc3c8fdd461ee19ed5708679d1c54ef54a5a30d4f33), same tasks and settings, only if prefix reaches 26/32 read and write, loses no net cases on any skill, gains at least two net on writing or safe repair across two families and adds no safety failures.",
            "Advance only for independent confirmation if both models meet this rule. A second model adds no new examples. Defer if blocked, conflicting replication, safety or target parity concerns. Otherwise keep existing spelling pending new evidence. No superiority claim or production decision.",
        ],
        "system": systems(), "cases": rows,
    }


def verify():
    plan = freeze()
    if json.loads(PLAN.read_text()) != plan:
        raise ValueError("frozen protocol or inputs changed")
    return plan


if __name__ == "__main__":
    if sys.argv[1:] == ["--freeze"]:
        with PLAN.open("x") as out:
            json.dump(freeze(), out, ensure_ascii=False, indent=2)
            out.write("\n")
    verify()
    print("Frozen inputs, prompts and scoring match.")
