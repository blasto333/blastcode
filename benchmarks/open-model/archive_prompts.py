"""Reconstruct old request hashes for saved evidence only. Never call a model."""
from generate import reading_prompt, suite_path
from generate import writing_prompt as prompt
import json
from pathlib import Path


HERE = Path(__file__).resolve().parent
ARCHIVED_GUIDES = {HERE / "compact/llms.txt"} | {
    HERE / "contexts" / (name + ".txt")
    for name in ("compose-public", "labels-public", "original", "paired-llms", "print-public", "updated")
}


def archived_bytes(path):
    """Restore the repository owner seen by past models only in archived guides."""
    path = path.resolve()
    data = path.read_bytes()
    if path in ARCHIVED_GUIDES:
        link = b"[Repository](https://github.com/blastoinc/blasto)"
        return data.replace(link, link.replace(b"blastoinc", b"blasto333"), 1)
    return data


def writing_prompt(task, quote=False, *, literal=False, header=False):
    text = prompt(task, quote, literal=literal)
    if header:
        fields = ", ".join(n + ": " + t for n, t in zip(task["names"], task["params"], strict=True))
        text += "\nStart main with this line:\nfn main(" + fields + ") {"
    return text


def bound_prompt(source, args):
    fields = source.split("fn main(", 1)[1].split(")", 1)[0].strip()
    values = []
    for param, value in zip(fields.split(",") if fields else [], args, strict=True):
        name, ty = param.split(":")
        literal = json.dumps(value, ensure_ascii=False) if ty.strip() == "str" else value
        values.append(f"{name.strip()} = {literal}")
    return source.rstrip() + "\n" + "\n".join(values) + "\nOutput:"
