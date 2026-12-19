"""Reconstruct the return pilot's 96 inputs offline from the frozen exercises."""

import hashlib
import json
from pathlib import Path
from random import Random
import re


READING = ("fresh-reading-v2/reading.json", "focus-reading.json")
WRITING = ("fresh-writing-v2/tasks.json", "focus-writing.json")
CARDS = "contexts/cards.txt"
DIGESTS = {
    READING[0]: "b0ebd5041550d7f14c013e28fad79933c84c6dfb920b02301e39ca2181336155",
    READING[1]: "9fedd7bf920ff983b453a63e684706c597c9cfca645b8f34b21ebeb4cdf0651f",
    WRITING[0]: "08750754de7fcd7e771a5f38450c56b3315d02e9a958897e0a86a35aa645d618",
    WRITING[1]: "c3788bea750432ddcffc1694a93df9f5bdfc64b295ee2594919cdfe6fe8c488a",
    CARDS: "a2cad7ddec7c4f95fbb8fa3c3cd7f3ac06cde4b5359bb9643bb5ede0dc0ee36c",
}
READ = "What does this program print? Reply with only the exact output.\n\n"
WRITE = (
    "Write a complete Blasto program in a single .blasto file. "
    "Return only source code, without Markdown or explanation. "
)
REPAIR = (
    "Restore the one missing delimiter in this Blasto program. "
    "Preserve every other character, including whitespace and the final newline. "
    "Output only the complete repaired program without code fences or explanation.\n\n"
)


def _fixture(root, filename):
    raw = (root / filename).read_bytes()
    if hashlib.sha256(raw).hexdigest() != DIGESTS[filename]:
        raise ValueError(f"Unexpected pilot fixture: {filename}")
    return raw.decode("utf-8")


def _helpers(root, filename):
    tasks = [t for t in json.loads(_fixture(root, filename)) if t["group"] == "helpers"]
    if len(tasks) != 8 or len({t["id"] for t in tasks}) != 8:
        raise ValueError(f"Expected eight distinct helper exercises in {filename}")
    return tasks


def _explicit(source):
    """Change only the final line of each helper in these fixed examples."""
    blocks = source.removesuffix("\n").split("\n\n")
    if not source.endswith("\n") or len(blocks) not in (2, 3):
        raise ValueError("Expected main and one or two helpers")
    for i, block in enumerate(blocks):
        header, *body, close = block.split("\n")
        if not body or close != "}":
            raise ValueError("Unexpected function body")
        if header.startswith("fn main("):
            continue
        if (not re.fullmatch(r"fn [\w.]+\(.*\) -> \w+(?: !pure)? \{", header)
                or not re.fullmatch(r"    [^;\n]+", body[-1])):
            raise ValueError(f"Unexpected helper shape: {header}")
        body[-1] = f"    return {body[-1][4:]};"
        blocks[i] = "\n".join([header, *body, close])
    return "\n\n".join(blocks) + "\n"


def _reading(task):
    source = task["source"]
    params, = re.findall(r"^fn main\(([^)]*)\) \{$", source, re.M)
    bindings = []
    for field, arg in zip(params.split(", "), task["args"], strict=True):
        name, kind = field.split(": ")
        value = json.dumps(arg, ensure_ascii=False) if kind == "str" else arg
        bindings.append(f"{name} = {value}")
    for arm, program in (("tail", source), ("return", _explicit(source))):
        user = READ + program + "\n".join(bindings) + "\nOutput:"
        yield dict(pair=task["id"], arm=arm, user=user, expected=task["expected"])


def _damaged(source, name):
    # Only the first print in main loses the helper call's closing parenthesis.
    # One example has two prints. A different helper contains nested calls.
    helper, main = source.split("\n\nfn main(")
    if not helper.startswith(f"fn {name}(") or len(helper.splitlines()) != 3:
        raise ValueError(f"Unexpected definition for {name}")
    first = main.splitlines()[1]
    if not re.fullmatch(rf"    print\({re.escape(name)}\(\w+(?:, \w+)*\)\);?", first):
        raise ValueError(f"Unexpected first print for {name}")
    return helper + "\n\nfn main(" + main.replace("))", ")", 1)


def rows(root: Path):
    """Yield the original rows in order. Only user and system are model inputs."""
    cards = _fixture(root, CARDS)
    explicit = cards.replace("put the answer last without a semicolon.",
                             "put return before the answer and end with a semicolon.")
    explicit = explicit.replace("    books * 20\n", "    return books * 20;\n")
    reading, writing, repair = [], [], []
    for filename in READING:
        for task in _helpers(root, filename):
            reading.extend(_reading(task))
    for filename in WRITING:
        # The original writing IDs retain '.json' for the focus set. Repair IDs omit it.
        label = filename.split("/")[0]
        for task in _helpers(root, filename):
            source = task["source"]
            for arm, system, program in (("tail", cards, source), ("return", explicit, _explicit(source))):
                writing.append(dict(pair=label + "-" + task["id"], arm=arm,
                                    user=WRITE + task["task"], system=system))
                pair = label.removesuffix("-writing.json") + "-" + task["id"]
                repair.append(dict(pair=pair, arm=arm, user=REPAIR + _damaged(program, task["helper"]),
                                   expected=program))
    for kind, group in (("reading", reading), ("writing", writing), ("repair", repair)):
        if len(group) != 32 or len({(r["pair"], r["arm"]) for r in group}) != 32:
            raise ValueError(f"Expected 16 distinct pairs for {kind}")
        Random(42).shuffle(group)
        for row in group:
            yield dict(kind=kind, **row)
