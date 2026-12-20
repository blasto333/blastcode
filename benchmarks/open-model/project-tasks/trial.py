"""Owner-run project experiments. Collect text first. Score only a reviewed file."""
import argparse
from contextlib import nullcontext
import hashlib
import json
import os
from pathlib import Path
import re
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import context
import metrics
import summary
import scoring
import hosted
import infer
import replay
import runner_sandbox
import server

HOSTED = ("openai", "anthropic", "gemini")
GROUPS = {"local-three": ["qwen15", "smol17", "llama3"], "local-six": list(infer.MODELS)}
SIZES = ("small", "medium", "large")
SKILLS = ("read", "build", "repair")
MODES = ("files", "saved", "cli")
BUDGET = {"locate": 64, "read": 256, "build": 1536, "repair": 384}
SCHEMA = 2  # The original study used the earlier language and different prompts.
GUIDE = (HERE.parent / "evaluation/cards.txt").read_text(encoding="utf8")
REPAIR_GUIDE = (
    "Return only one complete corrected Blasto helper starting with function. Keep the signature. "
    "Write exactly one return expression ending in a semicolon. Use only the parameters, whole "
    "numbers, simple quoted text, arithmetic, comparisons or condition ? value : value. "
    "Compare with === or !==. No comments, extra statements or tests."
)


def require(ok):
    if not ok:
        raise ValueError("Invalid project benchmark configuration or data")


def select(value, options):
    require(value in (*options, "all"))
    return options if value == "all" else (value,)


def cells(config):
    require(config.keys() in ({"size", "skill", "mode", "repeats"},
                              {"size", "skill", "mode", "repeats", "reading"}))
    require(config.get("reading", "helper") in ("helper", "output"))
    require(type(config["repeats"]) is int and 1 <= config["repeats"] <= 3)
    # Preserve the three-way lookup comparison, including archived requests.
    modes = ("direct",) if config["mode"] == "direct" else select(config["mode"], MODES)
    for repeat in range(1, config["repeats"] + 1):
        for size in select(config["size"], SIZES):
            for skill in select(config["skill"], SKILLS):
                for mode in (("none",) if skill == "build" else modes):
                    cell = dict(repeat=repeat, size=size, skill=skill, mode=mode)
                    if skill == "read" and config.get("reading") == "output":
                        cell["reading"] = "output"
                    yield cell


def steps(cell):
    return (cell["skill"],) if cell["mode"] in ("direct", "none") else ("locate", cell["skill"])


def configuration(env):
    choice = env["CHOICE"]
    require(choice in (*infer.MODELS, *GROUPS, *HOSTED))
    if choice in HOSTED:
        require(env.get("CONFIRM_COST") == "true")
    require(env["REPEATS"] in ("1", "2", "3"))
    config = dict(size=env["SIZE"], skill=env["SKILL"], mode=env["MODE"], repeats=int(env["REPEATS"]))
    if "READING" in env:
        config["reading"] = env["READING"]
    count = sum(len(steps(c)) for c in cells(config))
    if choice in HOSTED and count > 39:
        raise ValueError("Limit hosted runs to 39 requests. Use one repeat or fewer tasks.")
    return GROUPS.get(choice, [choice]), config


def plan(env):
    models, config = configuration(env)
    jobs = [step for c in cells(config) for step in steps(c)]
    budget = (f"{len(models)} model(s), {len(jobs)} requests per model at most. "
              f"Up to {sum(BUDGET[step] for step in jobs)} output tokens per model. "
              "Hosted providers may also bill for input. No automatic retries.")
    print(budget)
    if env.get("GITHUB_OUTPUT"):
        with open(env["GITHUB_OUTPUT"], "a", encoding="ascii") as out:
            print("models=" + json.dumps(models), file=out)
            print("paid=" + str(models[0] in HOSTED).lower(), file=out)
    if env.get("GITHUB_STEP_SUMMARY"):
        with open(env["GITHUB_STEP_SUMMARY"], "a", encoding="ascii") as out:
            print(budget, file=out)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def maps(cli):
    for size in SIZES:
        root = HERE / "fixtures" / size
        context.check(root, cli)
        require(context.index(root, "saved") == context.index(root, "cli", cli))


def messages(system, question):
    return [dict(role="system", content=system), dict(role="user", content=question)]


def elapsed(start):
    return round((time.perf_counter_ns() - start) / 1_000_000)


def attempt(cell, cli, ask):
    """Only public prompts and one selected source file reach the model."""
    size, skill, mode = (cell[k] for k in ("size", "skill", "mode"))
    row = dict(**cell, context_ms=0, turns=[])
    task = scoring._task(size, skill)
    root = HERE / "fixtures" / size

    def call(step, prompt):
        limit = BUDGET[step]
        key = digest(json.dumps([step, limit, prompt], sort_keys=True).encode())
        reply = ask(key, prompt, limit)
        require(reply.keys() == {"text", "finish", "elapsed_ms", "prompt_tokens", "completion_tokens"})
        require(isinstance(reply["text"], str) and len(reply["text"].encode()) <= 65536)
        require(reply["finish"] in ("stop", "length", "blocked", "context"))
        for field in ("elapsed_ms", "prompt_tokens", "completion_tokens"):
            require(type(reply[field]) is int and 0 <= reply[field] < 10**8)
        row["turns"].append(dict(request=key, **reply))
        return reply

    if skill == "build":
        call("build", messages(GUIDE, task["task"]))
        return row

    question = task[skill + "_task"]
    start = time.perf_counter_ns()
    if mode == "direct":
        name = task["entry"]
    else:
        listing = context.index(root, mode, cli)
        row["context_ms"] = elapsed(start)
        lookup = call("locate", messages(
            "Select the one file needed for this request. Return only its filename including .blasto.",
            question + "\n\nAvailable files\n" + listing))
        if lookup["finish"] != "stop":
            return row
        start = time.perf_counter_ns()
        name = lookup["text"].strip()
        if name not in context.index(root, "files").splitlines():
            row["context_ms"] += elapsed(start)
            return row
    source = context.open_file(root, name)
    row["context_ms"] += elapsed(start)
    system = ("The file has been selected. Give only the helper name on line one. "
              "Then give the exact printed lines of the original code. No formatting or explanation."
              if skill == "read" else REPAIR_GUIDE)
    if cell.get("reading") == "output":
        # Keep file selection identical. Ask for just the output even if a wrong
        # file was selected. Never use the expected file or answer as a hint.
        system = "Predict what main prints with the listed inputs. Return only its exact output."
        user = source + "\nCommand line arguments in order: " + json.dumps(task["read_args"]) + "\nOutput:"
    else:
        user = question + "\n\nFile " + name + "\n" + source
    call(skill, messages(system, user))
    return row


def collect(env, cli, out):
    models, config = configuration(env)
    label = env["LABEL"]
    require(label in models and not out.exists())
    paid = label in HOSTED
    key = env.get("PROVIDER_KEY", "") if paid else ""
    model = env["MODEL_ID"] if paid else label
    require(not paid or (key and key not in model and not out.with_suffix(".partial.json").exists()))
    # Only the live-map arm uses the CLI while collecting. Validate snapshots separately.
    if config["skill"] != "build" and config["mode"] in ("all", "cli"):
        maps(cli)

    def ask(_, prompt, limit):
        start = time.perf_counter_ns()
        if paid:
            data = hosted.ask(label, model, key, prompt, limit)
            data.pop("reasoning_tokens", None)
        else:
            body = json.dumps(dict(model=model, messages=prompt, temperature=0, seed=42,
                                   max_tokens=limit)).encode()
            data = infer.ask(model, body)
        return dict(elapsed_ms=elapsed(start), **data)

    with (nullcontext() if paid else server.running(label)):
        rows = []
        for cell in cells(config):
            try:
                rows.append(attempt(cell, cli, ask))
            except Exception:
                # Save only complete attempts, never the failed response or provider diagnostics.
                if paid and rows:
                    with out.with_suffix(".partial.json").open("x", encoding="utf8") as file:
                        json.dump(dict(incomplete=True, model=model, label=label, rows=rows), file, indent=2)
                raise
    data = dict(schema=SCHEMA, config=config, label=label, model=model, rows=rows)
    raw = (json.dumps(data, indent=2) + "\n").encode()
    require(len(raw) <= 8 << 20)
    with out.open("xb") as stream:
        stream.write(raw)
    print(f"Review {len(rows)} answers before scoring. SHA-256 {digest(raw)}")


def checked(raw, reviewed, cli):
    require(len(raw) <= 8 << 20 and digest(raw) == reviewed)
    data = json.loads(raw, object_pairs_hook=hosted.unique)
    require(data.keys() == {"schema", "config", "label", "model", "rows"})
    require(type(data["schema"]) is int and data["schema"] == SCHEMA)
    require(isinstance(data["rows"], list))
    label = data["label"]
    require(os.environ.get("LABEL", label) == label)
    require((label in infer.MODELS and label == data["model"]) or
            (label in HOSTED and re.fullmatch(r"[a-zA-Z0-9][\w-]*(?:\.[\w-]+)*", data["model"], re.ASCII)
             and len(data["model"]) <= 128))
    for cell, row in zip(cells(data["config"]), data["rows"], strict=True):
        require(isinstance(row["turns"], list) and 1 <= len(row["turns"]) <= 2)
        replies = iter(row["turns"])

        def recorded(key, _prompt, _limit):
            saved = next(replies, None)
            require(isinstance(saved, dict))
            turn = dict(saved)
            require(turn.pop("request") == key)
            return turn

        expected = attempt(cell, cli, recorded)
        require(type(row["context_ms"]) is int and 0 <= row["context_ms"] < 10**8)
        expected["context_ms"] = row["context_ms"]
        require(expected == row)
    return data


def scored_rows(data, command, seed=0):
    rows = []
    for row in data["rows"]:
        turns = row["turns"]
        answer = turns[-1]
        finish = answer["finish"]
        lookup = row["mode"] in MODES
        if lookup and len(turns) == 1 and finish == "stop":
            finish = "selection"
        selection = turns[0]["text"] if len(turns) == 2 else ""
        result = scoring.score(row["size"], row["skill"], selection, answer["text"], finish, command,
                               direct=row["mode"] == "direct", output_only=row.get("reading") == "output",
                               seed=seed)
        costs = {k: sum(t[k] for t in turns) for k in ("elapsed_ms", "prompt_tokens", "completion_tokens")}
        entry = scoring._task(row["size"], "read")["entry"] if lookup else ""
        rows.append(dict(model=data["model"], size=row["size"], skill=row["skill"], mode=row["mode"],
                         selection=turns[0]["text"] if lookup else "", entry=entry,
                         context_ms=row["context_ms"], finish=finish, **costs, **result))
    return rows


def score(data, command, seed=0):
    rows = scored_rows(data, command, seed)
    reading = data["config"].get("reading", "helper")
    note = ("Reading requires exact output" + (" and the helper name." if reading == "helper" else " only.")
            + "\n\n") if data["config"]["skill"] in ("all", "read") else ""
    inputs = (f"Fixed cases plus eight extra per build and repair task using seed {seed}."
              if seed else "Fixed cases only.")
    return "\n\n".join(("# TypeScript-style Blasto projects", note + inputs, summary.report(rows), metrics.report(rows)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("plan")
    for name in ("maps", "controls", "collect", "score"):
        sub = commands.add_parser(name)
        sub.add_argument("--blasto", type=Path, required=True)
        if name in ("collect", "score"):
            sub.add_argument("--out", type=Path, required=True)
        if name in ("score", "controls"):
            sub.add_argument("--docker", action="store_true")
            sub.add_argument("--seed", type=int, default=0, help="Add eight inputs per task with seed 1–999999")
        if name == "score":
            sub.add_argument("--input", type=Path, required=True)
            sub.add_argument("--reviewed", required=True)
    args = parser.parse_args()
    if args.command == "plan":
        return plan(os.environ)
    if args.command == "collect":
        return collect(os.environ, args.blasto, args.out)
    maps(args.blasto)
    if args.command == "maps":
        return
    if not 0 <= args.seed <= 999999:
        parser.error("Use 0 for fixed inputs or a seed from 1 to 999999")
    if args.command == "score":
        with args.input.open("rb") as stream:
            data = checked(stream.read((8 << 20) + 1), args.reviewed, args.blasto)
    command = (runner_sandbox if args.docker else replay).sandbox(args.blasto)
    scoring.controls(command, args.seed)
    print(f"Project references passed on both targets. Input seed {args.seed}.")
    if args.command == "score":
        result = score(data, command, args.seed)
        with args.out.open("x", encoding="utf8") as stream:
            stream.write(result)


if __name__ == "__main__":
    main()
