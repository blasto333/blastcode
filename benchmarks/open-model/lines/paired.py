"""Compare an owner-trained adapter to the same base. Save text, never run a reply."""
import argparse
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "compact")]
import bench
import study

MODEL = "qwen05"
CONFIG = dict(suite="lines", limit="all", skill="both", guide="paired", budget="standard", repeats="1")


def fingerprint():
    rows = []
    for _, arm, skill, task in bench.selection(CONFIG):
        req = bench.messages(MODEL, CONFIG, arm, skill, task)
        rows.append([arm, skill, task["id"], bench.fingerprint(MODEL, req)])
    return dict(requests=bench.infer.digest(bench.encode(rows)),
                writing=bench.infer.digest((HERE / "write.json").read_bytes()),
                reading=bench.infer.digest((HERE / "read.json").read_bytes()))


def head_to_head(base, adapted):
    """Keep the model and request bytes identical, including each writing prompt."""
    results = {}
    for variant, data in (("base", base), ("adapter", adapted)):
        if data["config"] != CONFIG or data["label"] != MODEL:
            raise ValueError("Different run settings")
        results[variant] = bench.validated(data)
    return counts_for(*results.values())


def counts_for(base, adapted):
    counts = {}
    for (old, _), (new, _) in zip(base, adapted, strict=True):
        if old["request"] != new["request"]:
            raise ValueError("Unpaired model requests")
        key = old["skill"] + "-" + old["arm"]
        entry = counts.setdefault(key, dict(questions=0, base_tokens=0, adapter_tokens=0,
                                             base_unfinished=0, adapter_unfinished=0))
        entry["questions"] += 1
        for label, row in (("base", old), ("adapter", new)):
            entry[label + "_tokens"] += row["prompt_tokens"] + row["completion_tokens"]
            entry[label + "_unfinished"] += row["finish"] != "stop"
        if old["skill"] == "read":
            for field, value in dict(base=old["correct"], adapter=new["correct"],
                                     gained=new["correct"] and not old["correct"],
                                     lost=old["correct"] and not new["correct"]).items():
                entry[field] = entry.get(field, 0) + int(value)
    return counts


def compare(adapter, output, weights, *, archive=None):
    bench.verify_inputs()
    if fingerprint() != study.load("pair-design.json"):
        raise ValueError("Writing or reading questions changed")
    output.mkdir()
    digest = bench.infer.digest(adapter.read_bytes())
    replies = []
    for name, extra in (("base", None), ("adapter", adapter)):
        with bench.server.running(MODEL, local_weights=weights, adapter=extra, local_archive=archive):
            data = bench.collect(CONFIG, MODEL, MODEL, None, already_running=True)
        bench.validated(data)
        (output / (name + ".json")).write_bytes(bench.encode(data))
        replies.append(data)
    report = dict(adapter_sha256=digest, comparisons=head_to_head(*replies))
    (output / "summary.json").write_bytes(bench.encode(report))
    print(json.dumps(report, indent=2))
    print("Review writing answers as text. No writing answers have been executed.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--adapter", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--weights", type=Path, default=Path("inputs/qwen05.gguf"))
    parser.add_argument("--archive", type=Path, help="Use the cached pinned llama.cpp tar.gz offline")
    args = parser.parse_args()
    compare(args.adapter, args.out, args.weights, archive=args.archive)
