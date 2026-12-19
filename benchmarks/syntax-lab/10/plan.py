"""Reconstruct the preregistration from evaluation inputs only. No model calls."""
import hashlib
import json
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
DATA = HERE.parents[1] / "open-model"
sys.path.insert(0, str(HERE))
import dialect

ARMS = ("dots", "range")
MODEL = "qwen2.5-coder-1.5b-instruct"
WEIGHTS = "cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046"
FAMILIES = {
    "accumulation": "mural relay stamps folds reading",
    "numbered lines": "photos cabletags proofread signups checkpoints payments squares ferry",
    "indexed list": "mail pantry rainchart hatrow",
    "repeated text": "chant stickers",
}
LIMITS = {"reading": 64, "writing": 384, "repair": 96}
RULE = "Use an exclusive for loop of the form for i in start..stop { ... }. Stop before stop."
MISSING = "BROKEN"


def digest(value):
    if not isinstance(value, str):
        value = json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",", ":"))
    return hashlib.sha256(value.encode()).hexdigest()


def file_hash(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inventory():
    # Only published exercise suites, never replies, summaries or adapter data.
    paths = sorted(p for glob in ("*-reading.json", "*-writing.json", "reading.json",
                                  "tasks.json", "holdout.json", "probes.json", "text-transfer.json",
                                  "fresh-reading-v2/reading.json", "fresh-writing-v2/tasks.json")
                   for p in DATA.glob(glob))
    seen = {"source": set(), "task": set()}
    for path in [*DATA.glob("*train.json"), *DATA.glob("training-v2/*/*.json")]:
        for row in json.loads(path.read_text()):
            for key in seen:
                seen[key].add(row[key].strip())
    selected = {}
    suites = {}
    for path in paths:
        name = str(path.relative_to(DATA))
        rows = json.loads(path.read_text())
        excluded = {"no_source": 0, "no_range": 0, "inclusive": 0}
        for row in rows:
            source = row.get("source")
            if not source:
                excluded["no_source"] += 1
            elif not re.search(r"\bfor \w+ in [^{\n]*\.\.", source):
                excluded["no_range"] += 1
            elif "..=" in source:
                excluded["inclusive"] += 1
            else:
                for key in seen.keys() & row.keys():
                    text = row[key].strip()
                    if text in seen[key]:
                        raise ValueError(f"Repeated {key}: {row['id']}")
                    seen[key].add(text)
                if row["id"] in selected or len(dialect.bounds(source, "dots")) != 1:
                    raise ValueError(row["id"])
                selected[row["id"]] = (name, row)
        suites[name] = dict(sha256=file_hash(path), rows=len(rows), excluded=excluded)
    return suites, selected


def examples(skill, arm):
    path = "reading.txt" if skill == "reading" else "short-v3.txt"
    guide = (DATA / "contexts" / path).read_text()
    guide = guide.replace(" Write `1..=3` for 1, 2, 3 in a loop or test range.", "")
    guide = guide.replace("test cost(2) == 6\n\n", "")
    if arm == "range":
        guide = guide.replace("0..n", "range(0, n)")
    return guide


def damage(source, arm):
    [(_, _, lo, hi)] = dialect.bounds(source, arm)
    return source[:lo] + MISSING + source[hi:]


def question(row, skill, arm):
    source = dialect.convert(row["source"], "dots", arm)
    rule = RULE if arm == "dots" else RULE.replace("start..stop", "range(start, stop)")
    if skill == "reading":
        fields = source.split("fn main(")[1].split(")")[0].split(",")
        lines = [source.rstrip()]
        for param, value in zip(fields, row["args"], strict=True):
            name, ty = param.strip().split(": ")
            lines.append(name + " = " + (json.dumps(value, ensure_ascii=False) if ty == "str" else value))
        return "\n".join([*lines, "Output:"])
    if skill == "writing":
        return ("Write a complete Blasto program in a single .blasto file. Return only source code, "
                "without Markdown or explanation. " + rule + "\n" + row["task"])
    # Supply only the damaged loop line. The body, original stop and tests stay private.
    line = next(line.strip() for line in damage(source, arm).splitlines() if MISSING in line)
    return ("Repair one Blasto loop header. " + rule + "\n" + row["task"] +
            "\nReplace only BROKEN with the correct stop expression. "
            "Return only the repaired header line including the opening brace, "
            "without Markdown or explanation. Keep everything else identical.\n" + line)


def payload(row, skill, arm):
    return dict(model=MODEL, temperature=0, seed=42, max_tokens=LIMITS[skill], stream=False,
                messages=[dict(role="system", content=examples(skill, arm)),
                          dict(role="user", content=question(row, skill, arm))])


def cases(row):
    return row["cases"] if "cases" in row else [[row["args"], row["expected"]]]


def make_plan():
    suites, selected = inventory()
    items = {}
    order = []
    for skill in LIMITS:
        for key, (path, row) in selected.items():
            if (skill == "reading") != ("args" in row):
                continue
            [family] = [f for f, ids in FAMILIES.items() if key in ids.split()]
            item = items.setdefault(key, dict(suite=path, family=family, source=digest(row["source"]),
                                             inputs_and_expected=cases(row), requests={}))
            item["requests"][skill] = {a: digest(payload(row, skill, a)) for a in ARMS}
            order.append([skill, key, ARMS[len(order) % 2]])
    return dict(
        session=10, protocol="56f31debff0de19be12265c1f33cfac3e9c2ea23",
        branch="codex/syntax-10", base="main", compiler_and_data="900e0cbce6f309ec62406faf692cfc38e03b9f2a",
        arms=dict(dots="start..stop", range="range(start, stop)"),
        semantics="Both visit start through stop minus one. Empty when start >= stop. No inclusive loops.",
        selection="All published open-model reading and writing exercise rows with an exclusive for range in source. "
                  "Exclude missing source, inclusive and other constructs. Reject training matches by trimmed source or task. "
                  "Use all selected writing tasks again for repair. Public pilot, no independent holdout.",
        suites=suites, items=items, skill_id_first_arm=order,
        hashes="SHA-256 of file bytes, UTF-8 source, or sorted compact UTF-8 JSON request including both messages.",
        prompts="plan.py payload() using contexts/reading.txt or short-v3.txt without its test and inclusive sentence. "
                "Only range spelling differs. Named inputs for reading. No hidden cases, answers or histories.",
        model=dict(name=MODEL, quantization="Q4_K_M", gguf=WEIGHTS, adapter=None, server="llama.cpp b8076",
                   archive="76ea35f22639c3bdf4524f0e1248d6bad0b2e758c0f898bc29611b9bdcc73e44",
                   context=4096, slots=1, cpu_threads=4, seed=42, temperature=0, max_tokens=LIMITS, attempts=1),
        scoring=dict(
            all="No retries or compiler corrections. Unfinished, unsafe or failed attempts count as failures. "
                "Report builds, successes, paired gains/losses by ID, Wilson 95% descriptive intervals "
                "and total prompt + completion tokens divided by successes per skill and arm.",
            reading="Exact expected text with zero or one final LF. No other normalization.",
            code="Remove one optional outer Markdown code fence and one optional final LF. Inspect before compiling. "
                 "Validate dialect, lower to dots. Check, build and run offline in disposable isolation on Linux and WASI. "
                 "Require matching main parameter names, types and order, no required helpers here, "
                 "real requested range doing the work (inspect), all tests and exact stdout including LF on all saved inputs.",
            repair="Replace only the first stop expression with BROKEN. Supply task and corrupted header only. "
                   "Accept only that header line with a valid stop expression. Protect all other bytes, including start, "
                   "body, signature and external cases. Splice on a copy and score as code. Separately count byte-exact restoration.",
            off_by_one="For wrong predictions and runnable wrong programs, flag outputs matching the reference "
                       "with stop shifted by +1 or -1 on a distinguishing input. Skip underflow and out-of-bounds variants. "
                       "Record IDs and case indices by direction. These are symptoms. Separately flag attempted inclusive spelling.",
            edges="Saved proofread is empty. Photos starts at 2. Checkpoints 7 through 7 and squares 1 are singletons. "
                  "Also check photos 2..3 and 4..2 as non-model equivalence probes only.",
        ),
        decision="Defer first on incomplete or unsafe evidence. Otherwise keep dots if range has no net gain "
                 "on any skill or regresses on at least two. Advance for independent confirmation only for net gains "
                 "on at least two skills with no other net loss, safety regression or increase in off-by-one tasks. Otherwise defer. "
                 "No remaining disjoint families or second pinned local model for a repeat. No claim of superiority or 26/32.",
    )


def frozen():
    plan = json.loads((HERE / "protocol.json").read_text())
    if plan != make_plan():
        raise ValueError("inputs or requests differ from the freeze")
    return plan


if __name__ == "__main__":
    if sys.argv[1:] == ["--freeze"]:
        with (HERE / "protocol.json").open("x") as out:
            json.dump(make_plan(), out, ensure_ascii=False, indent=2)
            out.write("\n")
    print(len(frozen()["skill_id_first_arm"]), "frozen pairs")
