"""Reconstruct the frozen stimuli. The model client gets a separate file."""
import argparse
import hashlib
import json
import re
import runpy
from pathlib import Path

HERE = Path(__file__).resolve().parent
DATA = HERE.parents[1] / "open-model"
POSTAGE = "blind-writing.json:postage"
ARMS = ("if", "ternary")
HOLE = "?body"


def digest(data):
    return hashlib.sha256(data.encode() if isinstance(data, str) else data).hexdigest()


def encode(data):
    return json.dumps(data, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()


def messages_hash(req):
    return digest(encode([{"role": k, "content": req[k]} for k in ("system", "user")]))


def load_row(case):
    name, key = case["id"].split(":")
    row, = (x for x in json.loads((DATA / name).read_bytes()) if x["id"] == key)
    if digest(encode(row)) != case["row_sha256"] or digest(row["source"]) != case["source_sha256"]:
        raise ValueError("Changed exercise " + case["id"])
    return row


# Fixture renderer for the reviewed source hashes only. Never use it on
# a reply. Both compilers parse replies directly, without normalization.
SIMPLE = re.compile(r'\bif ([^{}\n]+) \{ ([^{}\n]+) \} else \{ ([^{}\n]+) \}')
INLINE = {
    "blind-reading.json:carwash": ("extra", "price + extra"),
    "fresh-reading.json:bridge": ("toll", "toll + 3"),
    "mixed-reading.json:matinee": ("price", "tickets * price"),
    "paired-reading.json:scoreboard": ("winner", "winner"),
    POSTAGE: ("base", "base + 3"),
}


def render(case, variant):
    source = load_row(case)["source"]
    matches = list(SIMPLE.finditer(source))
    if variant not in ARMS or len(matches) != case["choices"] or HOLE in source:
        raise ValueError("Unexpected choice sites")
    choices = [m[0] if variant == "if" else "{} ? {} : {}".format(*m.groups()) for m in matches]
    pieces, end = [], 0
    for match, text in zip(matches, choices, strict=True):
        pieces.extend([source[end:match.start()], text])
        end = match.end()
    program = "".join(pieces) + source[end:]
    expression = choices[-1]
    if case["id"] in INLINE:
        # Inline a total, side-effect-free local on both sides. Only ?:
        # under arithmetic needs grouping. A false arm nests to the right.
        name, site = INLINE[case["id"]]
        prefix = f"    let {name} = {choices[0]};\n"
        if program.count(prefix) != 1 or program.count(site) != 1 + (site == name):
            raise ValueError("Ambiguous local")
        program = program.replace(prefix, "")
        rhs = choices[0]
        if site != name and variant == "ternary":
            rhs = "(" + rhs + ")"
        replacement = site.replace(name, rhs)
        program = program.replace(site, replacement).replace(name, choices[0])
        if len(choices) == 2:
            expression = expression.replace(site, replacement).replace(name, choices[0])
    if "write" in case["skills"] and program.count(expression) != 1:
        raise ValueError("Repair must have a unique region")
    return program, expression


def requests(plan):
    for path, expected in plan["files"].items():
        if digest((HERE / path).read_bytes()) != expected:
            raise ValueError("Changed dependency " + path)
    prompts = runpy.run_path(str(DATA / "generate.py"))
    read = (DATA / "contexts/reading.txt").read_text()
    short = (DATA / "contexts/short-v3.txt").read_text().replace("test cost(2) == 6\n\n", "")
    example = 'if ok { "On" } else { "Off" }'
    if short.count(example) != 1:
        raise ValueError("Expected one choice example")
    for skill in ("read", "write", "repair"):
        cases = [c for c in plan["cases"] if skill in c["skills"]]
        for i, case in enumerate(cases):
            row = load_row(case)
            for variant in ARMS[::(-1 if i % 2 else 1)]:
                source, expression = render(case, variant)
                if digest(source) != case["render_sha256"][variant]:
                    raise ValueError("Changed rendering")
                spelling = plan["spelling"][variant]
                system = short.replace(example, spelling)
                instruction = plan["require"].replace("SPELLING", spelling)
                if case["id"] == POSTAGE:
                    instruction += plan["nested"]
                if skill == "read":
                    system = read
                    user = prompts["bound_prompt"](source, row["args"])
                elif skill == "write":
                    user = prompts["writing_prompt"](row) + "\n" + instruction
                else:
                    broken = source.replace(expression, HOLE)
                    if digest(broken) != case["broken_sha256"]:
                        raise ValueError("Mismatched repair")
                    user = "\n".join([row["task"], instruction, plan["repair"], broken])
                yield dict(skill=skill, id=case["id"], variant=variant, system=system, user=user,
                           max_tokens=plan["max_tokens"][skill])


def frozen():
    plan = json.loads((HERE / "protocol.json").read_bytes())
    rows = list(requests(plan))
    if len(rows) != 192 or digest(encode(rows)) != plan["requests_sha256"]:
        raise ValueError("Request set differs from protocol")
    return plan, rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", nargs="?", type=Path)
    args = parser.parse_args()
    protocol, rows = frozen()
    if args.out:
        with args.out.open("xb") as stream:
            stream.write(encode(rows))
    print(len(rows), "requests", protocol["requests_sha256"])
