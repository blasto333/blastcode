"""Reconstruct the frozen requests from existing public exercises. No model I/O."""
import hashlib
import json
import re
from pathlib import Path

HERE = Path(__file__).resolve().parent
DATA = HERE.parents[1] / "open-model"
ARMS = ("current", "plus")
# Whole, simple statements in the reviewed fixtures only. Never parse replies here.
SITE = re.compile(r"(?m)^( +)((\w+) = \3 \+ (\w+);)$")
CONTROLS = {"museum", "garden"}
FAMILIES = {
    "straight or conditional": "coffee museum thaw stamps cupcakes lake garden",
    "range": "mural savings tower relay loop markers",
    "list sum": "bowling bus trail fresh-reading/steps tips drums hillwalk readinglog",
    "count": "kites overtime winstreak walking rain tally freethrows warmdays prices bins",
    "two accumulators": "market",
    "while": "cards-reading/steps plants watercan",
}
MODEL = {"model": "qwen2.5-coder-1.5b-instruct", "temperature": 0, "seed": 42, "max_tokens": 384}
INSTRUCTIONS = {
    "current": "For addition to a mutable local, use x = x + n;",
    "plus": "For addition to a mutable local, use x += n;",
}


def digest(text):
    return hashlib.sha256(text.encode()).hexdigest()


def encoded(obj):
    return json.dumps(obj, ensure_ascii=False, sort_keys=True, separators=(",", ":"))


def fixtures():
    training = [row for path in [*DATA.glob("*train.json"), *DATA.glob("training-v2/*/*.json")]
                for row in json.loads(path.read_text())]
    seen = {row["source"].strip() for row in training}
    prompts = {row["task"].strip() for row in training}
    for skill, paths in [
        ("read", [*DATA.glob("*reading.json"), DATA / "fresh-reading-v2/reading.json"]),
        ("write", [*DATA.glob("*writing.json"), DATA / "fresh-writing-v2/tasks.json",
                   *(DATA / f"{suite}.json" for suite in ("tasks", "probes", "holdout", "text-transfer"))]),
    ]:
        for path in sorted(paths):
            for row in json.loads(path.read_text()):
                key = f'{path.relative_to(DATA).with_suffix("")}/{row["id"]}'
                source = row.get("source", "")
                if source:
                    if not SITE.search(source):
                        continue
                    if source.strip() in seen:
                        raise ValueError(f"Repeated source {key}")
                    seen.add(source.strip())
                elif key not in {"tasks/loop", "tasks/prices", "fresh-writing/bins", "fresh-writing/markers"}:
                    continue
                if skill == "write" and row["task"].strip() in prompts:
                    raise ValueError(f"Repeated prompt {key}")
                yield skill, key, row


def family(key):
    name = key.split("/")[-1]
    match, = [f for f, names in FAMILIES.items() if {key, name}.intersection(names.split())]
    return match


def spelling(source, arm):
    if arm == "current":
        return source
    return SITE.sub(r"\1\3 += \4;", source)


def damage(source, arm):
    """Keep indentation and all surrounding bytes protected. Damage the first site."""
    match = SITE.search(source)
    before = source[:match.start(2)]
    after = spelling(source[match.end(2):], arm)
    broken = f"{match[3]} = {match[4]};"
    return before, broken, after


def examples(skill, arm):
    file = "reading" if skill == "read" else "short-v3"
    context = (DATA / f"contexts/{file}.txt").read_text()
    # Remove even the guide's unrelated inline test from both writing contexts.
    return spelling(context.replace("test cost(2) == 6\n\n", ""), arm)


def request(skill, row, arm):
    if skill == "read":
        source = spelling(row["source"], arm)
        fields = source.split("fn main(", 1)[1].split(")", 1)[0].split(",")
        bindings = []
        for param, arg in zip(fields, row["args"], strict=True):
            name, typ = param.split(":")
            value = encoded(arg) if typ.strip() == "str" else arg
            bindings.append(f"{name.strip()} = {value}")
        prompt = source.rstrip() + "\n" + "\n".join(bindings) + "\nOutput:"
    elif skill == "write":
        prompt = ("Write a complete Blasto program in a single .blasto file. Return only source code, "
                  "without Markdown or explanation. " + row["task"] +
                  "\nUse a mutable local to accumulate the result. " + INSTRUCTIONS[arm])
    else:
        before, broken, after = damage(row["source"], arm)
        prompt = (f"Fix line {before.count(chr(10)) + 1}. It overwrites a mutable local. "
                  "It should add the same amount to the previous value instead. " + INSTRUCTIONS[arm] +
                  "\nReturn only the replacement statement on one line, without Markdown or explanation.\n\n"
                  + before + broken + after)
    return dict(MODEL, messages=[{"role": "system", "content": examples(skill, arm)},
                                 {"role": "user", "content": prompt}])


def studies():
    tasks = list(fixtures())
    for skill, key, row in tasks:
        yield skill, key, row
    for _, key, row in tasks:
        if "source" in row and row["id"] not in CONTROLS:
            yield "repair", key, row


def inputs(row):
    if "cases" in row:
        return row["cases"], row.get("params", ["u32"])
    fields = row["source"].split("fn main(", 1)[1].split(")", 1)[0].split(",")
    return [[row["args"], row["expected"]]], [s.split(":")[1].strip() for s in fields]


def manifest():
    entries = []
    for i, (skill, key, row) in enumerate(studies()):
        cases, params = inputs(row)
        entry = dict(skill=skill, id=key, family=family(key), first=ARMS[i % 2],
                     row_sha256=digest(encoded(row)), cases=cases, params=params,
                     request_sha256={arm: digest(encoded(request(skill, row, arm))) for arm in ARMS})
        if "source" in row:
            entry["source_sha256"] = digest(row["source"])
            entry["updates"] = [m[2] for m in SITE.finditer(row["source"])]
        if skill == "repair":
            entry["broken"] = damage(row["source"], "current")[1]
        entries.append(entry)
    return entries


def verify():
    plan = json.loads((HERE / "protocol.json").read_text())
    if manifest() != plan["pairs"] or plan["sampling"] != MODEL:
        raise ValueError("The selected rows, requests, settings or expected behavior changed")
    return plan


if __name__ == "__main__":
    print(len(verify()["pairs"]), "frozen pairs verified")
