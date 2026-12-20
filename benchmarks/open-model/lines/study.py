"""Local CPU comparison. Only the fixed file list, question or source goes to inference."""
import argparse
import json
from pathlib import Path
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "compact")]
import bench
from bench import infer, server

READ = ("public", "named", "demo")
FIND = ("files", "files-list", "map", "map-list")
ARMS = READ + FIND
DEMO = """
Example:
function main(name: string, cups: u32): void {
    console.log("Guest ", name);
    console.log("Cups ", cups);
}
name = "Mia"
cups = 7
Output:
Guest Mia
Cups 7

Now return every printed line of the next program.
"""


def load(name):
    return json.loads((HERE / name).read_bytes(), object_pairs_hook=bench.report.unique)


def options(task, signatures=None):
    """Six fixed, disjoint menus of four. No shuffling based on the right answer."""
    names = sorted(load("signatures.json") if signatures is None else signatures)
    menus = [names[i::6] for i in range(6)]
    return next(group for group in menus if task["id"] + ".blasto" in group)


def request(model, task, arm):
    if arm in READ:
        base = "public" if arm == "public" else "compact"
        message = bench.messages(model, {"budget": "standard"}, base, "read", task)
        if arm == "demo":
            message["messages"][0]["content"] += DEMO
        return message
    return file_request(model, task, arm, load("signatures.json"))


def file_request(model, task, arm, signatures):
    if arm not in FIND:
        raise ValueError("Unknown comparison")
    names = options(task, signatures)
    menu = "\n".join(name + (" | " + signatures[name] if arm.startswith("map") else "")
                     for name in names)
    prompt = load("find.json")[task["id"]] + "\n\nAvailable files\n" + menu
    body = dict(model=model, temperature=0, seed=42, max_tokens=64, messages=[
        dict(role="system", content="Select the one file needed for this request. "
             "Return only its filename including .blasto."),
        dict(role="user", content=prompt)])
    if arm.endswith("-list"):
        # llama.cpp limits generation to the same four literals the user sees.
        body["grammar"] = "root ::= " + " | ".join(json.dumps(s) for s in names)
    return body


def requests(model, arms):
    if model not in infer.MODELS or not arms or set(arms) - set(ARMS):
        raise ValueError("Unknown experiment")
    for arm in arms:
        for task in load("read.json"):
            body = json.dumps(request(model, task, arm)).encode()
            yield dict(model=model, arm=arm, id=task["id"], request=infer.digest(body)), body


def frozen():
    files = ["read.json", "signatures.json", "find.json", "../evaluation/llms.txt",
             "../compact/models.json", "../evaluation/focus.txt"]
    return dict(files={p: infer.digest((HERE / p).read_bytes()) for p in files},
                requests={m: infer.digest(b"\n".join(body for _, body in requests(m, ARMS)))
                          for m in infer.MODELS})


def collect(model, arms, output):
    if frozen() != load("design.json"):
        raise ValueError("The comparison no longer matches its frozen prompts")
    with output.open("x", encoding="utf8", newline="\n") as stream:
        for info, body in requests(model, arms):
            start = time.perf_counter_ns()
            result = infer.ask(model, body)
            elapsed = round((time.perf_counter_ns() - start) / 1_000_000)
            print(json.dumps(dict(**info, **result, ms=elapsed)), file=stream, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("model", choices=list(infer.MODELS))
    parser.add_argument("output", type=Path)
    opts = parser.parse_args()
    bench.verify_inputs()
    with server.running(opts.model):
        collect(opts.model, ARMS, opts.output)
