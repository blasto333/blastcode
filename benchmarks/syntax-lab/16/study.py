"""Frozen session 16 materials. Only request() constructs model inputs."""
from hashlib import sha256
import json
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
DATA = HERE.parents[1] / "open-model"
FILES = {"reading": DATA / "fresh-reading-v2/reading.json",
         "writing": DATA / "fresh-writing-v2/tasks.json"}
LANGS = {"blasto": "Blasto", "python": "Python", "typescript": "TypeScript", "rust": "Rust"}
BUDGETS = {"reading": 64, "writing": 384, "repair": 384}
MODEL = "qwen2.5-coder-1.5b-instruct"
BASE = "900e0cbce6f309ec62406faf692cfc38e03b9f2a"
RULES = "56f31debff0de19be12265c1f33cfac3e9c2ea23"
TYPES = {
    "python": {"str": "str", "bool": "bool", "i32": "int", "u32": "int", "i64": "int"},
    "typescript": {"str": "string", "bool": "boolean", "i32": "number", "u32": "number", "i64": "number"},
    "rust": {"str": "&str", "bool": "bool", "i32": "i32", "u32": "u32", "i64": "i64"},
}
# One existing example per skill, translated in parallel. No test row as an example.
READ = {
    "blasto": 'fn main(age: u32) {\n    let mut next = age;\n    next = next + 1;\n    print(next)\n}',
    "python": 'def main(age: int) -> None:\n    next = age\n    next = next + 1\n    print(next)',
    "typescript": 'function main(age: number): void {\n    let next = age;\n    next = next + 1;\n    console.log(next);\n}',
    "rust": 'fn solve(age: u32) {\n    let mut next = age;\n    next = next + 1;\n    println!("{next}");\n}',
}
WRITE = {
    "blasto": 'fn pages(books: u32) -> u32 !pure {\n    books * 20\n}\n\nfn main(title: str, books: u32) {\n    print(title, " ", pages(books))\n}',
    "python": 'def pages(books: int) -> int:\n    return books * 20\n\ndef main(title: str, books: int) -> None:\n    print(title, pages(books))',
    "typescript": 'function pages(books: number): number {\n    return books * 20;\n}\n\nfunction main(title: string, books: number): void {\n    console.log(title, pages(books));\n}',
    "rust": 'fn pages(books: u32) -> u32 {\n    books * 20\n}\n\nfn solve(title: &str, books: u32) {\n    println!("{} {}", title, pages(books));\n}',
}


def digest(text):
    return sha256(text.encode()).hexdigest()


def suite(skill):
    return "writing" if skill == "repair" else skill


def tasks(skill):
    return json.loads(FILES[suite(skill)].read_bytes())


def block(skill, row):
    return 1 if row["group"] in ("words", "choices", "formatting", "conditions") else 2


def cells():
    for stage in (1, 2):
        for skill in BUDGETS:
            for i, row in enumerate(tasks(skill)):
                if block(skill, row) != stage:
                    continue
                # Rotate first language, keep all four conditions together.
                for j in range(4):
                    lang = list(LANGS)[(i + j) % 4]
                    yield f'{skill}/{row["id"]}/{lang}', skill, row, lang


def reference(skill, row, lang):
    if lang == "blasto":
        return row["source"]
    return json.loads((HERE / f"{suite(skill)}.json").read_bytes())[row["id"]][lang]


def fields(row):
    if "task" in row:
        # Read the ordered CLI parameters from the request alone.
        return re.findall(r'(\w+) \((\w+)\)', row["task"].split(". ", 1)[0])
    return re.findall(r'(\w+): (\w+)', row["source"].split("fn main(")[1].split(")")[0])


def entry(lang):
    return "solve" if lang == "rust" else "main"


def header(row, lang):
    args = ", ".join(f"{name}: {TYPES.get(lang, {}).get(t, t)}" for name, t in fields(row))
    return {"blasto": "fn main(" + args + ") {", "python": "def main(" + args + ") -> None:",
            "typescript": "function main(" + args + "): void {", "rust": "fn solve(" + args + ") {"}[lang]


def wrap(row, lang, code):
    """Adapt only the valid CLI values in the saved domain. No output rewriting."""
    if lang == "blasto":
        return code
    args = []
    for i, (_, ty) in enumerate(fields(row)):
        if lang == "python":
            value = f"sys.argv[{i+1}]"
            arg = value if ty == "str" else f'{value} == "true"' if ty == "bool" else f"int({value})"
        elif lang == "typescript":
            value = f"process.argv[{i+2}]"
            arg = value if ty == "str" else f'{value} === "true"' if ty == "bool" else f"Number({value})"
        else:
            value = f"args[{i+1}]"
            arg = "&" + value if ty == "str" else f"{value}.parse::<{ty}>().unwrap()"
        args.append(arg)
    call = entry(lang) + "(" + ", ".join(args) + ")"
    return code + "\n" + {
        "python": "import sys\n" + call + "\n",
        "typescript": "export {};\ndeclare const process: { argv: string[] };\n" + call + ";\n",
        "rust": "fn main() {\n    let args: Vec<String> = std::env::args().collect();\n    " + call + ";\n}\n",
    }[lang]


def damage(src, lang):
    """Remove the last ')' on the first output line of the entry function."""
    lines = src.split("\n")
    call = {"rust": "println!(", "typescript": "console.log("}.get(lang, "print(")
    i = next(i for i, line in enumerate(lines) if line.lstrip().startswith(call))
    j = lines[i].rindex(")")
    lines[i] = lines[i][:j] + lines[i][j+1:]
    return "\n".join(lines), i


def request(skill, row, lang):
    name = LANGS[lang]
    if skill == "reading":
        inputs = []
        for (key, ty), value in zip(fields(row), row["args"], strict=True):
            inputs.append(key + " = " + (json.dumps(value, ensure_ascii=False) if ty == "str" else value))
        prompt = (f"Read this {name} program. Call {entry(lang)} with the named inputs below. "
                  "Return only the exact printed lines, without Markdown or explanation.\n\n"
                  f"Example:\n{READ[lang]}\nage = 7\nOutput:\n8\n\nProgram:\n"
                  + reference(skill, row, lang).rstrip() + "\n" + "\n".join(inputs) + "\nOutput:")
    elif skill == "writing":
        job = row["task"].split(". ", 1)[1].replace("In main,", f"In {entry(lang)},")
        if "Define one pure helper" in job:
            spec, rest = job.split(". ", 1)
            for ty, dst in TYPES.get(lang, {}).items():
                result = "String" if lang == "rust" and ty == "str" else dst
                spec = spec.replace(f"({ty})", f"({dst})").replace("returning " + ty, "returning " + result)
            job = spec + ". " + rest
        prompt = (f"Write the complete typed {name} functions. Use the exact entry header below. "
                  "A separate driver supplies the typed inputs in order. Do not add a driver, imports or tests. "
                  "Return only source code, without Markdown or explanation.\n\n"
                  f"Example:\n{WRITE[lang]}\n\nEntry header:\n{header(row, lang)}\n\n{job}")
    else:
        broken, _ = damage(reference(skill, row, lang), lang)
        prompt = (f"Fix the missing closing parenthesis in the first output call in this {name} code. "
                  "Change only that line. Keep all other lines byte for byte. Return the complete corrected "
                  "source, without Markdown or explanation.\n\n" + broken)
    return dict(model=MODEL, seed=42, temperature=0, max_tokens=BUDGETS[skill],
                messages=[dict(role="user", content=prompt)])


def cases(row):
    return row["cases"] if "task" in row else [[row["args"], row["expected"]]]
