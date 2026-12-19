"""Rebuild matched prompts offline. Only --collect contacts a loopback model."""
import argparse
import hashlib
import http.client
import json
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
BENCH = HERE.parents[1] / "open-model"
MODELS = {"qwen": "qwen2.5-coder-1.5b-instruct", "smol": "smollm2-1.7b-instruct"}
GUIDE = "contexts/cards.txt"
SUITES = ("focus-writing.json", "fresh-writing-v2/tasks.json")
PROMPT = ("Write a complete Blasto program in a single .blasto file. "
          "Return only source code, without Markdown or explanation. ")
NAME = r"[a-z][a-z0-9_]*"
TYPE = r"(?:str|bool|i32|i64|u32)"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def fields(text, plain):
    parts = text.split(", ") if plain else re.split(r", | then ", text)
    pattern = rf"({NAME}): ({TYPE})" if plain else rf"({NAME}) \(({TYPE})\)"
    tokens = []
    for field in parts:
        match = re.fullmatch(pattern, field)
        if not match or match[1] in [name for name, _ in tokens]:
            raise ValueError(f"Unsupported field in brief: {field}")
        tokens.append(match.groups())
    return ", ".join(f"{name}: {kind}" for name, kind in tokens)


def headers(brief):
    """Read only the two opening sentences in either frozen task format."""
    first, second, _ = brief.split(". ", 2)
    main = re.fullmatch(r"Write a Blasto program with main\((.+)\)", first)
    if main:
        helper = re.fullmatch(
            rf"Define one !pure helper named ({NAME}) with parameters (.+) "
            rf"in the same order and result type ({TYPE})", second)
        if not helper:
            raise ValueError(second)
        inputs, args = fields(main[1], True), fields(helper[2], True)
    else:
        main = re.fullmatch(r"Write a Blasto program with main taking (.+)", first)
        helper = re.fullmatch(
            rf"Define one pure helper named ({NAME}) taking (.+) and returning ({TYPE})", second)
        if not (main and helper):
            raise ValueError(first + ". " + second)
        inputs = fields(main[1], False)
        args = inputs if helper[2] == "the same inputs in order" else fields(helper[2], False)
    if helper[1] == "main":
        raise ValueError("Expected a distinct helper")
    return f"fn main({inputs})", f"fn {helper[1]}({args}) -> {helper[3]} !pure"


def grammar(brief):
    # The two declarations can appear in either order. Their bodies must balance
    # braces, but may contain incorrect syntax, types, calls or calculations.
    main, helper = map(json.dumps, headers(brief))
    return (r'root ::= ws (main ws helper | helper ws main) ws' + "\n"
            f'main ::= {main} ws block\n'
            f'helper ::= {helper} ws block\n'
            r'block ::= "{" ([^{}"] | quoted | block)* "}"' + "\n"
            r'quoted ::= "\"" ([^"\\] | "\\" [^\n])* "\""' + "\n"
            r'ws ::= [ \t\n]*' + "\n")


def tasks(confirm=False):
    if confirm:
        for filename in ("a", "b"):
            for row in json.loads((HERE / "confirm" / f"{filename}.json").read_bytes()):
                yield filename + "-" + row["id"], row
        return
    for filename in SUITES:
        for task in json.loads((BENCH / filename).read_bytes()):
            if task["group"] == "helpers":
                yield filename.split("/")[0] + "-" + task["id"], task


def request(model, brief, controlled):
    messages = [{"role": "system", "content": (BENCH / GUIDE).read_text(encoding="utf-8")},
                {"role": "user", "content": PROMPT + brief}]
    body = dict(model=MODELS[model], temperature=0, seed=42, max_tokens=384, messages=messages)
    if controlled:
        body["grammar"] = grammar(brief)
    return json.dumps(body).encode("ascii")


def manifest(confirm=False):
    items = list(tasks(confirm))
    files = {"guide": digest((BENCH / GUIDE).read_bytes())}
    if confirm:
        for name in ("a.json", "b.json"):
            files[name] = digest((HERE / "confirm" / name).read_bytes())
    if len(items) != 16 or len(dict(items)) != 16:
        raise ValueError("Expected 16 distinct exercises")
    return {
        "fixtures": files if confirm else {
            path: digest((BENCH / path).read_bytes().replace(b"\r\n", b"\n")) for path in (*SUITES, GUIDE)
        },
        "requests": {
            model: {pair: {arm: digest(request(model, task["task"], arm == "headers"))
                           for arm in ("free", "headers")} for pair, task in items}
            for model in MODELS
        },
    }


def check(confirm=False):
    folder = HERE / "confirm" if confirm else HERE
    protocol = json.loads((folder / "protocol.json").read_bytes())
    if manifest(confirm) != protocol["pins"]:
        raise ValueError("Exercise or request changed")


def ask(body):
    conn = http.client.HTTPConnection("127.0.0.1", 18437, timeout=180)
    try:
        conn.request("POST", "/v1/chat/completions", body, {"Content-Type": "application/json"})
        response = conn.getresponse()
        if response.status != 200:
            raise RuntimeError(f"Local server returned {response.status}")
        data = json.loads(response.read(1024 * 1024))
    finally:
        conn.close()
    if data["model"] != json.loads(body)["model"]:
        raise ValueError("Unexpected model alias")
    choice = data["choices"][0]
    return dict(sha256=digest(body), finish=choice["finish_reason"],
                text=choice["message"]["content"], usage=data["usage"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--confirm", action="store_true", help="Use the independent tasks")
    parser.add_argument("--model", choices=MODELS)
    parser.add_argument("--arm", choices=["free", "headers"])
    parser.add_argument("--collect", type=Path, help="Write new answers from a local model")
    args = parser.parse_args()
    check(args.confirm)
    if not args.collect and not (args.model or args.arm):
        print("16 briefs, 64 pinned requests, no inference")
        return
    if not (args.collect and args.model and args.arm):
        parser.error("Use --collect, --model and --arm together")
    controlled = args.arm == "headers"
    with args.collect.open("x", encoding="utf-8", newline="\n") as out:
        for pair, task in tasks(args.confirm):
            body = request(args.model, task["task"], controlled)
            answer = ask(body)
            row = dict(pair=pair, grammar=digest(grammar(task["task"]).encode()) if controlled else None,
                       answer=answer)
            print(json.dumps(row, ensure_ascii=False), file=out, flush=True)
            print(args.model, args.arm, pair, answer["finish"], flush=True)


if __name__ == "__main__":
    main()
