"""Manual benchmark. Keep collection, inspection and isolated execution separate."""
import argparse
from contextlib import nullcontext
import json
import os
from pathlib import Path
import re
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import hosted
import infer
import metrics
import replay
import report
import runner_sandbox
import server
from generate import bound_prompt, reading_prompt, writing_prompt

INPUTS = HERE.parent / "evaluation"


def task_file(suite, skill):
    if suite == "lines":
        return HERE.parent / "lines" / f"{skill}.json"
    return INPUTS / f"{suite}-{skill}.json"


def verify_inputs():
    pins = json.loads((INPUTS / "sha256.txt").read_bytes(), object_pairs_hook=report.unique)
    files = [task_file(suite, skill) for suite in SUITES for skill in SKILLS["both"]]
    files += [INPUTS / name for name in ("llms.txt", "reading.txt", "focus.txt", "cards.txt")]
    files.append(HERE / "models.json")
    require({path.name: infer.digest(path.read_bytes()) for path in files} == pins,
            "benchmark fixtures, guides or model settings changed")


HOSTED = ("openai", "anthropic", "gemini")
SUITES = ("compact", "focus", "fresh-v2", "mixed", "cards", "lines")
GUIDES = {"public": ["public"], "compact": ["compact"], "paired": ["public", "compact"],
          "all": ["public", "compact", "extra"]}
SKILLS = {"both": ["read", "write"], "read": ["read"], "write": ["write"]}
LIMITS = {"standard": (64, 384), "long": (512, 768)}
PRESETS = {"local-six": list(infer.MODELS), "local-three": ["qwen15", "smol17", "llama3"],
           "frontier": list(HOSTED)}
OUT = Path("benchmark-output")
require = report.require


def tasks(suite, skill):
    require(suite in SUITES and skill in SKILLS["both"], "unknown suite")
    rows = json.loads(task_file(suite, skill).read_bytes(), object_pairs_hook=report.unique)
    if suite == "lines":
        count = 24 if skill == "read" else 12
        require(len(rows) == len({row["id"] for row in rows}) == count, "lines task count")
        # Only use the requested signature, never the reference source, in a writing prompt.
        if skill == "write":
            for row in rows:
                require(all(f"{name} ({kind})" in row["task"] for name, kind in
                            zip(row["names"], row["params"], strict=True)), "unstated input")
        return rows
    if skill == "write":
        for row in rows:
            # Only names already stated in the request can appear in a header.
            signature = row["source"].split("function main(", 1)[1].split(")", 1)[0]
            names = [arg.split(":")[0].strip() for arg in signature.split(",")]
            require(len(names) == len(row["params"]) and
                    all(re.search(r"\b" + re.escape(n) + r"\b", row["task"]) for n in names),
                    "unstated input name")
            row["names"] = names
    return rows


def selection(config):
    suite, number = config["suite"], config["limit"]
    require(suite in SUITES and number in ("1", "2", "4", "8", "16", "all"), "unknown subset")
    require(config["repeats"] in ("1", "2", "3") and config["budget"] in LIMITS, "budgets")
    skills, guides = SKILLS[config["skill"]], GUIDES[config["guide"]]
    for repeat in range(1, int(config["repeats"]) + 1):
        for guide in guides:
            for skill in skills:
                rows = tasks(suite, skill)
                # Sample across the file, including multiple categories for short runs.
                n = len(rows) if number == "all" else min(int(number), len(rows))
                extra = "examples" if skill == "read" else "header"
                arm = extra if guide == "extra" else guide
                for i in range(n):
                    yield repeat, arm, skill, rows[i * len(rows) // n]


def plan(env):
    config = {key: env[key.upper()] for key in ("suite", "limit", "skill", "guide", "budget", "repeats")}
    choice = env["CHOICE"]
    models = PRESETS.get(choice, [choice])
    require(all(m in infer.MODELS or m in HOSTED for m in models), "unknown model")
    count = len(list(selection(config)))
    paid = models[0] in HOSTED
    if env.get("OVERRIDE"):
        require(paid and len(models) == 1 and len(env["OVERRIDE"]) <= 128 and
                re.fullmatch(r"[A-Za-z0-9][\w-]*(?:\.[\w-]+)*", env["OVERRIDE"], re.ASCII),
                "only one hosted provider accepts a model ID override")
    if paid:
        require(env.get("CONFIRM_COST") == "true", "confirm hosted API cost before starting")
        require(count * len(models) <= 48, "reduce hosted selection to at most 48 total calls")
    require(count <= 192, "reduce selection to at most 192 calls per local model")
    return dict(config=config, models=models, requests=count, hosted=paid)


def preflight(spec, env):
    require(spec["hosted"], "hosted models only")
    for name in spec["models"]:
        key = name.upper()
        model = env.get("OVERRIDE") or env.get(key + "_MODEL", "")
        require(env.get("HAS_" + key) == "true" and len(model) <= 128 and
                re.fullmatch(r"[a-zA-Z0-9][\w-]*(?:\.[\w-]+)*", model, re.ASCII),
                f"check {key}_MODEL and {key}_API_KEY in blasto-models")


def messages(model, config, arm, skill, task):
    reading = skill == "read"
    if reading:
        guide = "reading" if arm == "examples" else "focus"
        make = reading_prompt if arm == "public" else bound_prompt
        user = make(task["source"], task["args"])
    else:
        guide = "cards"
        user = writing_prompt(task, header=arm == "header")
    path = INPUTS / ("llms.txt" if arm == "public" else guide + ".txt")
    return dict(model=model, temperature=0, seed=42,
                max_tokens=LIMITS[config["budget"]][int(not reading)],
                messages=[{"role": "system", "content": path.read_bytes().decode()},
                          {"role": "user", "content": user}])


def fingerprint(label, request):
    if label not in HOSTED:
        return infer.digest(json.dumps(request).encode())
    # Bind to the real endpoint and body, including the Gemini model in the URL.
    # Request headers containing the provider credential never enter the artifact.
    host, path, _, body = hosted.request(label, request["model"], "benchmark-placeholder-key",
                                         request["messages"], request["max_tokens"])
    return infer.digest((host + path + "\n").encode() + body)


def collect(config, label, model, key, *, already_running=False):
    hosted_run = label in HOSTED
    require(hosted_run or (model == label and label in infer.MODELS), "model")
    require(not hosted_run or (key and model and key not in model), "hosted model and API key required")
    rows = []
    with (nullcontext() if hosted_run or already_running else server.running(label)):
        for repeat, arm, skill, task in selection(config):
            request = messages(model, config, arm, skill, task)
            body = json.dumps(request).encode()
            start = time.perf_counter_ns()
            if hosted_run:
                reply = hosted.ask(label, model, key, request["messages"], request["max_tokens"])
            else:
                reply = infer.ask(label, body)
            ms = max(1, round((time.perf_counter_ns() - start) / 1_000_000))
            rows.append(dict(model=label, id=task["id"], skill=skill, arm=arm, repeat=repeat,
                             request=fingerprint(label, request), elapsed_ms=ms, **reply))
    return dict(config=config, label=label, model_id=model, rows=rows)


def validated(data):
    config, model, label = data["config"], data["model_id"], data["label"]
    expected = ((repeat, arm, skill, task, fingerprint(label, messages(model, config, arm, skill, task)))
                for repeat, arm, skill, task in selection(config))
    return validate_rows(data, expected)


def validate_rows(data, expected):
    """Check a journal against the exact ordered requests in a given study."""
    label, model = data["label"], data["model_id"]
    require(label in (*infer.MODELS, *HOSTED) and re.fullmatch(r"[a-zA-Z0-9][\w.-]{0,127}", model, re.ASCII),
            "model ID")
    require(label in HOSTED or model == label, "model mismatch")
    rows = data["rows"]
    require(0 < len(rows) <= (48 if label in HOSTED else 192), "count")
    checked = []
    for row, (repeat, arm, skill, task, digest) in zip(rows, expected, strict=True):
        for k, value in dict(repeat=repeat, arm=arm, skill=skill, id=task["id"], model=label).items():
            require(type(row[k]) is type(value) and row[k] == value, "unexpected order or task")
        require(digest == row["request"], "changed request")
        require(row["finish"] in ("stop", "length", "blocked")
                and isinstance(row["text"], str) and len(row["text"].encode()) <= 65536
                and all(type(row[k]) is int and 0 <= row[k] < 100_000_000
                        for k in ("prompt_tokens", "completion_tokens", "elapsed_ms"))
                and row["elapsed_ms"] > 0, "usage")
        if skill == "read":
            row = dict(row, correct=row["finish"] == "stop" and report.exact(row["text"], task["expected"]))
        checked.append((row, task))
    return checked


def encode(data):
    return (json.dumps(data, indent=2) + "\n").encode()


def scoring(pairs, command, approved):
    # Recompute suggestions against the selected compiler. Never run an unreviewed edit.
    runs, edits, queue = [], [], []
    for row, task in pairs:
        if row["skill"] != "write":
            continue
        identity = {k: row[k] for k in ("model", "arm", "id", "repeat")}
        source = replay.source(row["text"])
        if row["finish"] != "stop" or len(source.encode()) > 8192:
            first, changes = replay.rejected("unfinished" if row["finish"] != "stop" else "size"), None
        else:
            first, changes = replay.run(command, task, source, "first")
        item = dict(**identity, first=first, after=None)
        runs.append(item)
        if changes:
            code = replay.apply_edits(source, changes)
            edits.append(dict(**identity, code=code))
            queue.append((item, task, code))
    require(bool(runs), "no writing attempts")
    if approved:
        require(edits and infer.digest(encode(edits)) == approved, "changed or missing suggested copies")
        for item, task, code in queue:
            item["after"], _ = replay.run(command, task, code, "verify")
    return runs, edits


def scoring_inputs(pairs, suite, seed, *, writing=None):
    """Change only the scorer's cases. The model never sees the seed or answers."""
    if seed == "0":
        return pairs
    require(suite == "lines" and re.fullmatch(r"[1-9][0-9]{0,5}", seed), "expected a lines test seed")
    from lines.extra_cases import expand
    if writing is None:
        writing = tasks(suite, "write")
    generated = {task["id"]: task for task in expand(writing, int(seed))}
    return [(row, generated[task["id"]] if row["skill"] == "write" else task) for row, task in pairs]


def controls(command, pairs):
    seen = set()
    for row, task in pairs:
        if row["skill"] == "write" and task["id"] not in seen:
            seen.add(task["id"])
            check, _ = replay.run(command, task, task["source"], "verify")
            require(report.check_status(check, [v for _, v in task["cases"]]), "reference failed")


def publish(data, pairs, runs=None, edits=None, seed="0"):
    summary = metrics.summarize([r for r, _ in pairs], runs)
    title = f"## {data['label']} · `{data['model_id']}` · {data['config']['suite']}\n\n"
    lines = [title, metrics.markdown(summary)]
    files = {"summary.json": dict(summary=summary, config=data["config"], label=data["label"],
                                  model_id=data["model_id"], commit=os.environ.get("GITHUB_SHA"))}
    if seed != "0":
        files["summary.json"]["seed"] = seed
        lines.insert(1, f"Writing scores use five replacement cases per program with seed {seed}.\n")
    if runs is None:
        files["answers.json"] = data
    else:
        files["observations.json"] = runs
        if edits:
            files["suggestions.json"] = edits
            if not any(r["after"] for r in runs):
                lines.append("\nCompiler suggestions await separate review. Only first attempts were run.\n")
    OUT.mkdir(exist_ok=False)
    for name, value in files.items():
        raw = encode(value)
        (OUT / name).write_bytes(raw)
        if name in ("answers.json", "suggestions.json"):
            lines.append(f"\n`{name}` SHA-256 `{infer.digest(raw)}`\n")
    lines.append("\nInspect generated code before scoring. Check the source to confirm it "
                 "uses any required loops or calls any required helpers.\n")
    with Path(os.environ["GITHUB_STEP_SUMMARY"]).open("a", encoding="utf-8") as out:
        print("\n".join(lines), file=out)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("plan", "preflight", "collect", "score"))
    args = parser.parse_args()
    verify_inputs()
    env = os.environ
    if args.action == "score":
        require(re.fullmatch(r"[a-f0-9]{64}", env["REVIEWED"]) and
                (not env.get("EDIT_DIGEST") or re.fullmatch(r"[a-f0-9]{64}", env["EDIT_DIGEST"])),
                "expected SHA-256 digests")
        raw = Path("review-input/answers.json").read_bytes()
        require(len(raw) < 16_000_000 and infer.digest(raw) == env["REVIEWED"], "answer digest")
        data = json.loads(raw, object_pairs_hook=report.unique)
        require(data["label"] == env["LABEL"], "artifact label")
        seed = env.get("TEST_SEED", "0")
        pairs = scoring_inputs(validated(data), data["config"]["suite"], seed)
        command = runner_sandbox.sandbox(Path("target/release/blasto"))
        controls(command, pairs)
        runs, edits = scoring(pairs, command, env.get("EDIT_DIGEST"))
        publish(data, pairs, runs, edits, seed)
        return
    spec = plan(env)
    if args.action == "preflight":
        preflight(spec, env)
        return
    if args.action == "plan":
        with Path(env["GITHUB_OUTPUT"]).open("a") as out:
            print("models=" + json.dumps(spec["models"]), file=out)
            print("paid=" + str(spec["hosted"]).lower(), file=out)
        count = len(spec["models"]) * spec["requests"]
        print(f"{count} requests total. No retries. {spec['requests']} requests per model.")
        return
    label = env["LABEL"]
    require(label in spec["models"], "unexpected matrix entry")
    model = env.get("MODEL_ID") if spec["hosted"] else label
    data = collect(spec["config"], label, model, env.get("PROVIDER_KEY"))
    publish(data, validated(data))


if __name__ == "__main__":
    main()
