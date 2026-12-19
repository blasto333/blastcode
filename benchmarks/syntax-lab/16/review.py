"""Prepare a batch for manual inspection. No compilation or execution."""
import argparse
import json
import re
from pathlib import Path
from difflib import unified_diff

import study as s
from freeze import encoded, verify


def code(text):
    fence = re.fullmatch(r"```\w*\n(.*)\n```", text.strip(), re.DOTALL)
    return (fence[1] if fence else text).removesuffix("\n") + "\n"


def apply(src, edits):
    data = src.encode()
    result = bytearray()
    offset = 0
    for e in edits:
        start, end = e["start"], e["end"]
        if not offset <= start < end <= len(data):
            raise ValueError("Invalid compiler range")
        result += data[offset:start] + e["replace"].encode()
        offset = end
    return (result + data[offset:]).decode()


def read(path):
    return json.loads(path.read_bytes())


def journal(path):
    items = {}
    for line in path.read_text().splitlines():
        item = json.loads(line)
        key = item["key"]
        if key in items:
            raise ValueError(f"Duplicate {key}")
        items[key] = item
    return items


def file(folder, key):
    return folder / (key.replace("/", "-") + ".json")


def check_reply(item, reply):
    key, skill, row, lang = item
    if key != reply["key"] or s.digest(encoded(s.request(skill, row, lang))) != reply["request"]:
        raise ValueError(key)


def edited(item, result, reply):
    _, skill, row, lang = item
    if lang != "blasto" or skill == "reading" or not result.get("edits"):
        raise ValueError("No eligible edits")
    src = code(reply["text"]) if skill == "writing" else s.damage(row["source"], lang)[0]
    if result["program"] != s.digest(src):
        raise ValueError("Wrong suggestion input")
    return apply(src, result["edits"])


def show(item, reply, src, correction):
    key, skill, row, lang = item
    print("\n", key, reply["finish"])
    if skill == "writing" and not correction:
        print(repr(reply["text"]))
    else:
        ref = s.reference(skill, row, lang)
        if src == ref:
            print("Identical to reviewed reference after code extraction")
        else:
            for line in unified_diff(ref.splitlines(True), src.splitlines(True)):
                print(repr(line))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("responses", type=Path)
    parser.add_argument("batch", type=Path)
    parser.add_argument("--from-index", type=int, default=0)
    parser.add_argument("--stop", type=int, default=384)
    parser.add_argument("--suggestions", type=Path, nargs=2, metavar=("CONTROLS", "FIRST"))
    args = parser.parse_args()
    verify()
    with args.batch.open("x") as output:
        for item in list(s.cells())[args.from_index:args.stop]:
            key, skill, row, lang = item
            if skill == "reading":
                continue
            reply = read(file(args.responses, key))
            check_reply(item, reply)
            if args.suggestions:
                folder = args.suggestions[skill == "writing"]
                result = read(file(folder, key))
                if not result.get("edits"):
                    continue
                src = edited(item, result, reply)
            else:
                src = code(reply["text"])
            show(item, reply, src, args.suggestions)
            print(encoded(dict(key=key, source=s.digest(src), verdict="pending", reason="")), file=output)


if __name__ == "__main__":
    main()
