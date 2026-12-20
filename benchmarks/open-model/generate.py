"""Get one independent completion per task from a local, text-only chat server."""
import argparse
import hashlib
import http.client
import json
import re
from pathlib import Path
import time

HERE = Path(__file__).resolve().parent
INSTRUCTION = "Write a complete Blasto program in a single .blasto file. Return only source code, without Markdown or explanation. "


def suite_path(study, reading):
    if study == "fresh-v2":
        return HERE / ("fresh-reading-v2/reading.json" if reading else "fresh-writing-v2/tasks.json")
    return HERE / (study + ("-reading.json" if reading else "-writing.json"))


def live_path(path):
    """Map the original task names to the checked, current source fixtures."""
    name = str(path.resolve().relative_to(HERE))
    if name in ("probes.json", "tasks.json", "holdout.json") or name.endswith("train.json"):
        return path  # Language-neutral questions or the current training pool.
    names = {"fresh-reading-v2/reading.json": "fresh-v2-read.json",
             "fresh-writing-v2/tasks.json": "fresh-v2-write.json"}
    for suite in ("cards", "mixed", "focus"):
        names[suite + "-reading.json"] = suite + "-read.json"
        names[suite + "-writing.json"] = suite + "-write.json"
    return HERE / "evaluation" / names.get(name, name)


def writing_prompt(task, quote=False, *, literal=False, header=False):
    text = task["literal_task" if literal else "task"]
    if quote:
        for word in task["words"]:
            text, count = re.subn(r"\b" + re.escape(word) + r"\b", lambda m: '"' + m[0] + '"', text)
            if count != 1:
                raise ValueError(f"Ambiguous output word in {task['id']}")
    if header:
        fields = ", ".join(n + ": " + t for n, t in zip(task["names"], task["params"], strict=True))
        text += "\nStart main with this line:\nfunction main(" + fields + "): void {"
    return INSTRUCTION + text


def reading_prompt(source, args):
    return ("Read this Blasto program. What does it print? Return only the exact output, "
            "without Markdown or explanation. Command-line arguments in order as JSON: "
            + json.dumps(args, ensure_ascii=False) + "\n\n" + source)


def bound_prompt(source, args):
    """These fixtures use one simple typed main signature and positional inputs."""
    fields = source.split("function main(", 1)[1].split(")", 1)[0].strip()
    values = []
    for param, value in zip(fields.split(",") if fields else [], args, strict=True):
        name, ty = param.split(":")
        literal = json.dumps(value, ensure_ascii=False) if ty.strip() == "string" else value
        values.append(f"{name.strip()} = {literal}")
    return source.rstrip() + "\n" + "\n".join(values) + "\nOutput:"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rust", action="store_true", help="Run the same tasks in Rust 2021 with no Blasto context")
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--inputs", action="store_true", help="Use 16 multi-input writing tasks")
    parser.add_argument("--header", action="store_true", help="Show the opening line of main with --inputs")
    group.add_argument("--spacing", action="store_true", help="Use 16 text spacing tasks")
    parser.add_argument("--literal", action="store_true", help="Put spaces inside the quotes in --spacing")
    group.add_argument("--print", dest="printing", action="store_true", help="Use 24 output formatting tasks")
    group.add_argument("--transfer", action="store_true", help="Use the independent text transfer set")
    group.add_argument("--text", action="store_true", help="Use 16 text writing tasks")
    group.add_argument("--probes", action="store_true", help="Use the four extra tasks")
    group.add_argument("--holdout", action="store_true", help="Use the eight fresh tasks")
    group.add_argument("--read", action="store_true", help="Predict the output of the reading tasks")
    parser.add_argument("--bind", action="store_true", help="Label each argument with its parameter")
    parser.add_argument("--trace", action="store_true", help="Request a short execution table and output")
    study = parser.add_mutually_exclusive_group()
    study.add_argument("--fresh-v2", dest="study", action="store_const", const="fresh-v2",
                       help="Use the independent follow-up to the focused guides study")
    study.add_argument("--focus", dest="study", action="store_const", const="focus", help="Use the focused guides study")
    study.add_argument("--cards", dest="study", action="store_const", const="cards", help="Use the short examples study")
    study.add_argument("--compose", dest="study", action="store_const", const="compose", help="Use the recent two-input text and reading study")
    parser.add_argument("--mixed", action="store_true", help="Use the mixed reading or writing tasks")
    parser.add_argument("--labels", action="store_true", help="Use the label and decision tasks")
    parser.add_argument("--quote", action="store_true", help="Quote literal output words in --labels writing tasks")
    parser.add_argument("--paired", action="store_true", help="Use the paired reading or writing study")
    parser.add_argument("--blind", action="store_true", help="Use the 32-task reading or writing set")
    parser.add_argument("--fresh", action="store_true", help="Use second reading or writing set")
    parser.add_argument("--context", type=Path, help="Public llms.txt, read verbatim")
    parser.add_argument("--model", required=True)
    parser.add_argument("--port", type=int, default=18437)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    if args.rust == bool(args.context):
        parser.error("choose --rust or --context")
    context = b"" if args.rust else args.context.read_bytes()
    tasks = HERE / ("holdout.json" if args.holdout else "probes.json" if args.probes else "tasks.json")
    if args.inputs:
        if args.rust or args.blind or args.fresh or args.paired or args.labels or args.mixed:
            parser.error("--inputs uses its own Blasto tasks")
        tasks = HERE / "header-writing.json"
    if args.header and not args.inputs:
        parser.error("--header requires --inputs")
    if args.spacing:
        if args.rust or args.blind or args.fresh or args.paired or args.labels:
            parser.error("--spacing uses its own Blasto tasks")
        tasks = HERE / "spacing-writing.json"
    if args.literal and not args.spacing:
        parser.error("--literal requires --spacing")
    if args.printing:
        if args.rust or args.blind or args.fresh or args.paired:
            parser.error("--print uses its own Blasto tasks")
        tasks = HERE / "print-writing.json"
    if args.text or args.transfer:
        if args.rust or args.blind or args.fresh:
            parser.error("--text and --transfer each use their own Blasto tasks")
        tasks = HERE / ("text-transfer.json" if args.transfer else "text-writing.json")
    if args.read:
        if args.rust:
            parser.error("--read needs a Blasto context")
        tasks = HERE / "reading.json"
    if args.trace and not args.read:
        parser.error("--trace requires --read")
    if args.fresh:
        if args.probes or args.holdout or args.rust:
            parser.error("--fresh uses its own Blasto tasks")
        tasks = HERE / ("fresh-reading.json" if args.read else "fresh-writing.json")
    if args.blind:
        if args.probes or args.holdout or args.rust or args.fresh:
            parser.error("--blind uses its own Blasto tasks")
        tasks = HERE / ("blind-reading.json" if args.read else "blind-writing.json")
    if args.paired:
        if args.rust or args.probes or args.holdout or args.fresh or args.blind or args.text or args.transfer:
            parser.error("--paired uses its own Blasto tasks")
        tasks = HERE / ("paired-reading.json" if args.read else "paired-writing.json")
    if args.labels:
        if (args.rust or args.probes or args.holdout or args.blind or args.fresh
                or args.paired or args.text or args.transfer or args.printing):
            parser.error("--labels uses its own Blasto tasks")
        tasks = HERE / ("labels-reading.json" if args.read else "labels-writing.json")
    if args.mixed:
        if (args.rust or args.probes or args.holdout or args.blind or args.fresh or args.trace
                or args.paired or args.text or args.transfer or args.printing or args.spacing or args.labels):
            parser.error("--mixed uses its own Blasto tasks and direct prompts")
        tasks = HERE / ("mixed-reading.json" if args.read else "mixed-writing.json")
    if args.study:
        if (args.rust or args.probes or args.holdout or args.blind or args.fresh or args.trace
                or args.paired or args.text or args.transfer or args.printing or args.spacing
                or args.labels or args.mixed or args.inputs):
            parser.error(f"--{args.study} uses its own Blasto tasks and direct prompts")
        tasks = suite_path(args.study, args.read)
    if args.quote and (not args.labels or args.read):
        parser.error("--quote requires --labels writing tasks")
    if args.bind and (not args.read or args.trace):
        parser.error("--bind requires a direct reading task")
    digest = hashlib.sha256(context).hexdigest()
    args.out.mkdir(parents=True, exist_ok=False)
    (args.out / "llms.txt").write_bytes(context)
    data = live_path(tasks).read_bytes()
    suite = hashlib.sha256(data).hexdigest()
    for task in json.loads(data):
        prompt = (reading_prompt(task["source"], task["args"]) if args.read
                  else writing_prompt(task, args.quote, literal=args.literal, header=args.header))
        if args.bind:
            prompt = bound_prompt(task["source"], task["args"])
        if args.trace:
            prompt = prompt.replace("Return only the exact output, without Markdown or explanation.",
                "First make a short table of variable names and their values at each step. "
                "Then write OUTPUT on its own line followed by the exact printed lines. "
                "No quotes, Markdown or explanation after OUTPUT.")
        if args.rust:
            prompt = prompt.replace("Blasto", "Rust").replace(".blasto file", ".rs file using Rust 2021 and the standard library")
        messages = [{"role": "user", "content": prompt}]
        if context:
            messages.insert(0, {"role": "system", "content": context.decode("utf-8")})
        # Never share answers, test vectors, previous turns or compiler output.
        request = {
            "model": args.model, "temperature": 0, "seed": 42, "max_tokens": 64 if args.read and not args.trace else 384,
            "messages": messages,
        }
        conn = http.client.HTTPConnection("127.0.0.1", args.port, timeout=240)
        start = time.monotonic()
        try:
            conn.request("POST", "/v1/chat/completions", json.dumps(request).encode(),
                         {"Content-Type": "application/json"})
            response = conn.getresponse()
            if response.status != 200:
                raise SystemExit(f"Local model returned HTTP {response.status}")
            result = json.loads(response.read(1024 * 1024))
        finally:
            conn.close()
        answer = result["choices"][0]
        record = {
            "id": task["id"], "context_sha256": digest, "model": args.model,
            "prompt_sha256": hashlib.sha256(prompt.encode()).hexdigest(),
            "suite_sha256": suite,
            "seconds": round(time.monotonic() - start, 3), "usage": result["usage"],
            "finish": answer["finish_reason"], "text": answer["message"]["content"],
        }
        (args.out / (task["id"] + ".json")).write_text(
            json.dumps(record, ensure_ascii=False) + "\n", encoding="utf-8")
        print(task["id"], record["finish"], record["usage"]["completion_tokens"], flush=True)


if __name__ == "__main__":
    main()
