"""Audit only the earlier language's saved journals. Never run a reply or collect new ones."""
import argparse
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import compare_scores
import results
import study
from study import bench, infer

EVIDENCE = HERE / "evidence"
FIXTURES = EVIDENCE / "fixtures"
TRAINING = "28ed48e68f1247c1982d25fb230bf95c19f7d015592725bb1022654090477989"


def fixture(name):
    return json.loads((FIXTURES / name).read_bytes(), object_pairs_hook=bench.report.unique)


def reading():
    programs = fixture("read.json")
    signatures = fixture("signatures.json")
    demo = (FIXTURES / "demo.txt").read_bytes().decode()
    files = {name: infer.digest((FIXTURES / name).read_bytes())
             for name in ("read.json", "signatures.json")}
    for name in ("find.json", "../compact/llms.txt", "../compact/models.json", "../contexts/focus.txt"):
        files[name] = infer.digest(infer.archived_bytes(HERE / name))
    design = fixture("design.json")
    bench.require(files == design["files"], "archived guides or inputs")
    summaries = {}
    for model in infer.MODELS:
        requests = []
        for arm in study.ARMS:
            for task in programs:
                if arm in study.READ:
                    guide = "public" if arm == "public" else "compact"
                    message = json.loads(infer.request(model, "read", guide, task))
                    if arm == "demo":
                        message["messages"][0]["content"] += demo
                else:
                    message = study.file_request(model, task, arm, signatures)
                body = json.dumps(message).encode()
                info = dict(model=model, arm=arm, id=task["id"], request=infer.digest(body))
                requests.append((info, body))
        digest = infer.digest(b"\n".join(body for _, body in requests))
        bench.require(digest == design["requests"][model], "archived reading requests")
        rows = bench.report.load(EVIDENCE / (model + ".jsonl"))
        summaries[model] = results.summarize(rows, requests, programs, signatures)
    return summaries


def expected(model):
    arms = ("public", "compact") if model == "qwen05" else ("public", "compact", "header")
    skills = ("read", "write") if model == "qwen05" else ("write",)
    for arm in arms:
        for skill in skills:
            for row in fixture(skill + ".json"):
                yield 1, arm, skill, row, infer.digest(infer.request(model, skill, arm, row))


def validated(data, seed):
    model = data["label"]
    bench.require(model in ("qwen05", "qwen15"), "archived model")
    pairs = bench.validate_rows(data, expected(model))
    return bench.scoring_inputs(pairs, "lines", seed, writing=fixture("write.json"))


def paired(seed):
    bench.require(seed in ("0", "42"), "archived test seed")
    rows = [[arm, skill, row["id"], digest] for _, arm, skill, row, digest in expected("qwen05")]
    design = dict(requests=infer.digest(bench.encode(rows)),
                  writing=infer.digest((FIXTURES / "write.json").read_bytes()),
                  reading=infer.digest((FIXTURES / "read.json").read_bytes()))
    bench.require(design == fixture("pair-design.json"), "archived paired requests")
    suffix = "" if seed == "0" else "42"
    return compare_scores.compare_validated(EVIDENCE / "comparison", EVIDENCE / ("base-scores" + suffix),
                                            EVIDENCE / ("adapter-scores" + suffix), validated)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("report", choices=("reading", "paired", "paired42"))
    args = parser.parse_args()
    result = reading() if args.report == "reading" else paired("42" if args.report == "paired42" else "0")
    print(json.dumps(result, indent=2))
