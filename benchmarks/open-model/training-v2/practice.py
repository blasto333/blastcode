"""Export training chat examples offline, without executing programs or calling a model."""
import argparse
import json
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import export_pool
from generate import INSTRUCTION, bound_prompt

SKILLS = ("read", "write")
SIZES = ("all", "short", "medium", "long")


def program_size(source):
    lines = sum(bool(line.strip()) for line in source.splitlines())
    if not lines:
        raise ValueError("Empty training program")
    return "short" if lines <= 12 else "medium" if lines < 50 else "long"


def valid_argument(value, ty):
    if ty == "string":
        return "\0" not in value
    if ty == "boolean":
        return value in ("true", "false")
    signed = ty.startswith("i")
    if not re.fullmatch(r"[+-]?[0-9]+" if signed else r"\+?[0-9]+", value):
        return False
    bits = int(ty[1:])
    limit = 1 << (bits - 1 if signed else bits)
    return (-limit if signed else 0) <= int(value) < limit


def reading_source(source):
    """Remove the archive's standalone checks, which can reveal a requested answer."""
    parts, start = [], 0
    for token in export_pool.diversity.TOKEN.finditer(source):
        if token[0] != "test":
            continue
        offset = token.start()
        end = source.find("\n", offset)
        if end < 0:
            end = len(source)
        line = source[offset:end].rstrip()
        if (source[source.rfind("\n", 0, offset) + 1:offset].strip()
                or not re.fullmatch(r"test(?:\.each)?\([^;]*\);", line)):
            raise ValueError("Expected one complete test per line in the practice archive")
        parts.append(source[start:offset])
        start = end + 1
    return "".join(parts) + source[start:]


def examples(row):
    if row["kind"] == "write":
        yield INSTRUCTION + row["task"], row["source"]
        return

    # bound_prompt assumes a single, simple main with positional arguments.
    source = reading_source(row["source"])
    header = re.search(r"(?m)^[ \t]*function main\(([^()]*)\)\s*:\s*void\s*\{", source)
    if not header or source.count("function main(") != 1:
        raise ValueError(f"{row['id']}: expected one simple main signature")
    fields = header[1].strip()
    params = {}
    for field in fields.split(",") if fields else []:
        param = re.fullmatch(r"([A-Za-z_][A-Za-z_0-9]*)\s*:\s*(string|boolean|[iu](?:8|16|32|64))",
                             field.strip())
        if not param or param[1] in params:
            raise ValueError(f"{row['id']}: expected distinct typed arguments")
        params[param[1]] = param[2]
    for args, answer in row["cases"]:
        if len(args) != len(params) or not all(valid_argument(arg, ty)
                                              for arg, ty in zip(args, params.values())):
            raise ValueError(f"{row['id']}: inputs disagree with main")
        yield bound_prompt(source, args), answer


def export(out, skill, size="all", *, all_reading=False):
    if skill not in SKILLS or size not in SIZES or (all_reading and skill != "read"):
        raise ValueError("Unknown skill or size")
    export_pool.check_links(out)
    programs, lines = 0, []
    for record in export_pool.records():
        row = record["row"]
        if (row["kind"] != skill and not all_reading) or (size != "all" and program_size(row["source"]) != size):
            continue
        programs += 1
        # Reading prompts use the program and named inputs, keeping task and case answers separate.
        for prompt, answer in examples(dict(row, kind=skill)):
            messages = [{"role": "user", "content": prompt}, {"role": "assistant", "content": answer}]
            line = json.dumps({"messages": messages}, ensure_ascii=False, separators=(",", ":"))
            lines.append((line + "\n").encode())
    # Even a malformed final case must leave the destination untouched.
    with out.open("xb") as stream:
        stream.writelines(lines)
    return programs, len(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--skill", choices=SKILLS, required=True)
    parser.add_argument("--size", choices=SIZES, default="all",
                        help="Nonblank source lines: short 1–12, medium 13–49, long 50+ (default all)")
    parser.add_argument("--all-reading", action="store_true",
                        help="For read only, include predictions from the writing programs too")
    parser.add_argument("--out", type=Path, required=True, help="New JSONL file")
    args = parser.parse_args()
    try:
        programs, pairs = export(args.out, args.skill, args.size, all_reading=args.all_reading)
    except (OSError, ValueError, RecursionError) as error:
        parser.error(str(error))
    print(f"Exported {pairs} {args.skill} examples from {programs} programs to {args.out}")


if __name__ == "__main__":
    main()
