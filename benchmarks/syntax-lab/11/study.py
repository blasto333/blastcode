"""Reconstruct the pinned pairs without exposing scoring data to the model."""
import hashlib
import json
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
DATA = HERE.parents[1] / "open-model"
sys.path.insert(0, str(DATA))
from generate import bound_prompt, writing_prompt

ARMS = ("in", "of")
SKILLS = ("reading", "writing", "repair")
FAMILIES = {
    "fold": "bowling fuel trail steps tips drums hillwalk readinglog tide",
    "print": "typeface mealprep route birds chores boats itinerary",
    "count": "kites overtime walking rain tally warmdays bins prices",
    "break": "bus flowers daypack train freethrows",
    "continue": "market frost bakery",
    "lookup": "bellnotes",
    "reset": "winstreak",
    "nested": "fruitcups",
}
FAMILY = {name: group for group, ids in FAMILIES.items() for name in ids.split()}
# Exact output if *each* item is replaced with its zero-based position.
# Omit ill-typed comparisons/calls and the out-of-range lookup.
INDEX = {
    "bowling": "3", "fuel": "23", "bus": "2", "market": "4 items\n6 spent",
    "trail": "5 km", "overtime": "0", "route": "Bus 0\nBus 1", "frost": "2",
    "daypack": "1 kg left", "steps": "10", "tips": "$8", "walking": "0 long walks",
    "drums": "4", "boats": "0\n1", "mealprep": "Pack 0\nPack 1",
    "chores": "0\n1\n2", "fruitcups": "0 0\n0 1\n1 0\n1 1",
}
WRITE = "\nUse a list loop over the values to solve this task."
FIX = ("Replace the one ?? in the list loop with the missing word. Keep everything "
       "else unchanged. Return only the complete corrected Blasto source, "
       "without Markdown or explanation.\n\n")
# Only standalone, ordinary headers in the fixed exercise files. Never apply to replies.
HEADER = re.compile(r"(?m)^( *for [a-zA-Z_]\w* )in( (?:\w+|\[[^\]\n]+\]) \{)$")
MODEL = "qwen2.5-coder-1.5b-instruct"


def sha(data):
    if not isinstance(data, bytes):
        data = data.encode() if isinstance(data, str) else json.dumps(
            data, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()
    return hashlib.sha256(data).hexdigest()


def exercise_files():
    paths = set()
    for pattern in ("*reading.json", "*writing.json", "tasks.json", "holdout.json",
                    "probes.json", "text-transfer.json", "fresh-*-v2/*.json"):
        paths.update(DATA.glob(pattern))
    return sorted(paths)


def cases():
    train = {row[field].strip() for p in DATA.rglob("*.json") if "train" in str(p.relative_to(DATA))
             for row in json.loads(p.read_bytes()) for field in ("task", "source") if row[field]}
    result = {s: {} for s in SKILLS}
    for path in exercise_files():
        for task in json.loads(path.read_bytes()):
            name = task["id"]
            src = task.get("source", "")
            list_loop = HEADER.search(src)
            if not list_loop and not (path.name == "fresh-writing.json" and name in
                                      {"bins", "itinerary", "tide"} or
                                      path.name == "tasks.json" and name == "prices"):
                continue
            if name not in FAMILY or any(task.get(k, "").strip() in train for k in ("task", "source")):
                raise ValueError(name)
            kind = "reading" if "args" in task else "writing"
            if name in result[kind]:
                raise ValueError("Duplicate ID")
            result[kind][name] = (path, task)
            if list_loop:
                if ("//" in src or '"""' in src or src.count("for ") != len(HEADER.findall(src))
                        or "test " in src or name in result["repair"]):
                    raise ValueError("Outside the frozen header subset")
                result["repair"][name] = (path, task)
    if [len(result[s]) for s in SKILLS] != [25, 10, 31]:
        raise ValueError("Exercise inventory changed")
    return result


def source(task, arm, damage=False):
    matches = list(HEADER.finditer(task["source"]))
    if not matches or arm not in ARMS:
        raise ValueError("No list header")
    def sub(m):
        word = "??" if damage and m.start() == matches[0].start() else arm
        return m[1] + word + m[2]
    return HEADER.sub(sub, task["source"])


def vectors(task):
    return task["cases"] if "cases" in task else [[task["args"], task["expected"]]]


def request(skill, arm, task):
    if skill == "reading":
        guide = (DATA / "contexts/reading.txt").read_text()
        prompt = bound_prompt(source(task, arm), task["args"])
    else:
        guide = (DATA / "contexts/short-v3.txt").read_text().replace("test cost(2) == 6\n\n", "")
        if guide.count("for value in values") != 1:
            raise ValueError("Guide changed")
        guide = guide.replace("for value in values", f"for value {arm} values")
        prompt = writing_prompt(task) + WRITE if skill == "writing" else FIX + source(task, arm, True)
    return dict(model=MODEL, seed=42, temperature=0, max_tokens=64 if skill == "reading" else 384,
                messages=[dict(role="system", content=guide), dict(role="user", content=prompt)])


def pairs():
    for skill, group in cases().items():
        for name, (path, task) in group.items():
            yield skill, name, str(path.relative_to(DATA)), task


def manifest():
    rows = []
    for skill, name, path, task in pairs():
        req = {a: request(skill, a, task) for a in ARMS}
        # Each pair differs exclusively at the selected two-byte connectors.
        left, right = (json.dumps(r) for r in req.values())
        spans = [i for i, (x, y) in enumerate(zip(left, right, strict=True)) if x != y]
        if (not spans or len(spans) % 2 or any(
                j != i + 1 or left[i:i+2] != "in" or right[i:i+2] != "of"
                for i, j in zip(spans[::2], spans[1::2]))):
            raise ValueError("Unmatched pair")
        row = dict(skill=skill, id=name, family=FAMILY[name], file=path, row_sha256=sha(task),
                   expected=vectors(task), requests={a: sha(r) for a, r in req.items()})
        if "source" in task:
            row["source_sha256"] = {a: sha(source(task, a)) for a in ARMS}
        if skill == "writing":
            row["params"] = task.get("params", ["u32"])
        if skill == "reading":
            row["index_prediction"] = INDEX.get(name)
        rows.append(row)
    return dict(files={str(p.relative_to(DATA)): sha(p.read_bytes()) for p in exercise_files() +
                       [DATA / "generate.py", DATA / "contexts/short-v3.txt", DATA / "contexts/reading.txt"]},
                patch_sha256=sha((HERE / "of.patch").read_bytes()), plan_sha256=sha(Path(__file__).read_bytes()),
                pairs=rows)


def verify():
    plan = json.loads((HERE / "protocol.json").read_bytes())
    if manifest() != plan["frozen"]:
        raise ValueError("Protocol drift")
    return plan


if __name__ == "__main__":
    print(len(verify()["frozen"]["pairs"]), "verified pairs")
