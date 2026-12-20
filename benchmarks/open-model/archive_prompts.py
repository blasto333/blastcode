"""Reconstruct old request hashes for saved evidence only. Never call a model."""
from generate import reading_prompt, suite_path
from generate import writing_prompt as prompt
import json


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
