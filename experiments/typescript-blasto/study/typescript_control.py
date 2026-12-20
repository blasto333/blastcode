"""Freeze and collect the standard TypeScript prompts. No compilation or execution."""
import argparse
import json
import os
from pathlib import Path

import collect
from real_tasks import real_tasks

PIN = collect.HERE / "typescript-manifest.json"
GUIDE = """TypeScript takes typed inputs in main. Use number for integer inputs.
Use Math.trunc for integer division toward zero. Case conversion should affect ASCII only.
Print one value per console.log call with one newline. Join parts with no added spaces.
Only main prints. Example program

function twice(n: number): number {
    return n * 2;
}

function main(label: string, limit: number): void {
    const values = [2, 5];
    let total: number = 0;
    for (const value of values) {
        if (value <= limit) { total = total + value; }
    }
    console.log([label.trim(), " ", twice(total)].join(""));
}

Use === for equality, ok ? "A" : "B" for a choice and for (let i = 0; i < n; i++) for a loop from 0 up to but excluding n.
""" + collect.METHODS


def request(model, task):
    # Use the same user instructions, input labels and token limits. The shared
    # prompt formatter quotes strings when the underlying input type is str.
    data = dict(task, source={"familiar": task["source"]})
    if "broken" in task:
        data["broken"] = {"familiar": task["broken"]}
    if task["skill"] == "read":
        data["params"] = [[name, "str" if ty == "string" else ty] for name, ty in task["params"]]
    body = collect.request(model, "familiar", data)
    body["messages"][0]["content"] = GUIDE
    user = body["messages"][1]
    user["content"] = user["content"].replace("Write one complete Blasto program.",
                                               "Write one complete TypeScript program.", 1)
    return body


def trials(model, suite):
    for skill in collect.LIMITS:
        for task in suite:
            if task["skill"] == skill:
                yield task, "typescript", request(model, task)


def design():
    original = collect.verify(collect.HERE / "manifest.json")
    suite = list(real_tasks())
    for new, old in zip(suite, collect.tasks(), strict=True):
        for field in ("id", "skill", "request", "cases", "line"):
            if new.get(field) != old.get(field):
                raise ValueError(f"Changed problem: {old['id']} {field}")
        if new["skill"] == "repair":
            lines = zip(new["source"].splitlines(), new["broken"].splitlines(), strict=True)
            if [i for i, (a, b) in enumerate(lines, 1) if a != b] != [new["line"]]:
                raise ValueError(f"Invalid repair: {new['id']}")
    return dict(original_manifest_sha256=original, tasks_sha256=collect.digest(suite),
                requests_per_model=len(suite), requests_sha256={
                    model: collect.digest([body for _, _, body in trials(model, suite)])
                    for model in collect.MODELS})


def verify():
    pin = json.loads(PIN.read_bytes())
    if pin != design():
        raise ValueError("TypeScript control differs from the frozen protocol")
    return collect.digest(pin)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="mode", required=True)
    modes.add_parser("freeze")
    modes.add_parser("verify")
    sub = modes.add_parser("collect")
    sub.add_argument("--model", required=True, choices=collect.MODELS)
    sub.add_argument("--weights", required=True, type=Path)
    sub.add_argument("--out", required=True, type=Path)
    sub.add_argument("--port", type=int, default=18437)
    args = parser.parse_args()
    if args.mode == "freeze":
        pin = design()
        with PIN.open("x") as out:
            print(json.dumps(pin, indent=2), file=out)
        return
    stamp = verify()
    if args.mode == "verify":
        print(stamp)
        return
    if "CI" in os.environ or "GITHUB_ACTIONS" in os.environ:
        parser.error("No model collection in CI")
    collect.verify_weights(args.model, args.weights)
    with args.out.open("x", encoding="utf-8") as out:
        collect.collect(args.model, args.port, stamp, out, trials(args.model, list(real_tasks())))


if __name__ == "__main__":
    main()
