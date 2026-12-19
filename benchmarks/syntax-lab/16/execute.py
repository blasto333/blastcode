"""Run controls and individually reviewed answers. No model access."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path

import isolate
import study as s
from freeze import verify
from review import code, check_reply, edited, journal, file, read

WASI = (s.HERE.parents[2] / "tests/wasi.mjs").read_text()
EXT = {"blasto": "blasto", "typescript": "ts", "rust": "rs", "python": "py"}
BUILD = {
    "blasto": [["blasto", "build", "main.blasto", "-o", "program"],
               ["blasto", "build", "main.blasto", "--target", "wasm32-wasip1", "-o", "program.wasm"]],
    "rust": [["rustc", "--edition=2021", "-C", "overflow-checks=yes", "main.rs", "-o", "program"]],
    "python": [["python3", "-I", "-m", "py_compile", "main.py"]],
    "typescript": [["tsc", "--strict", "--noEmitOnError", "--target", "ES2022",
                    "--module", "commonjs", "main.ts"]]
}
RUN = {
    "blasto": [["./program"], ["node", "--no-warnings", "wasi.mjs", "program.wasm"]],
    "rust": [["./program"]], "python": [["python3", "-I", "main.py"]], "typescript": [["node", "main.js"]]
}


def suggest(src):
    check = ["blasto", "check", "main.blasto", "--json", "--suggest"]
    report, = isolate.run({"main.blasto": src}, [check], [])["builds"]
    info = json.loads(report["out"])
    if info.get("code") not in ("parse", "compile") and not info.get("ok"):
        raise ValueError(report)
    return {"diagnostic": info.get("code"), "edits": info.get("edits", [])}


def trial(row, lang, src, damaged=False, assistance=False):
    wrapped = s.wrap(row, lang, src)
    files = {"main." + EXT[lang]: wrapped}
    if lang == "blasto":
        files["wasi.mjs"] = WASI
    runs = [] if damaged else [cmd + args for cmd in RUN[lang] for args, _ in s.cases(row)]
    outcome = isolate.run(files, BUILD[lang], runs)
    builds = outcome["builds"]
    if not builds or any(b["status"] in (124, 125) or b["status"] < 0 for b in builds):
        raise RuntimeError(f"Investigate tool failure: {builds}")
    compiled = len(builds) == len(BUILD[lang]) and all(b["status"] == 0 for b in builds)
    result = dict(program=s.digest(wrapped), build=[b["status"] for b in builds])
    if not compiled:
        last = builds[-1]
        result["error"] = (last["err"] or last["out"]).strip().split("\n")[0][:200]
        if lang == "blasto" and assistance:
            result.update(suggest(src))
    else:
        if len(outcome["runs"]) != len(runs):
            raise ValueError("Incomplete execution")
        result["runs"] = [[r["status"], r["out"], r["err"]] for r in outcome["runs"]]
    return result


def success(row, lang, result):
    want = [[0, output + "\n", ""] for _, output in s.cases(row)]
    return result.get("build") == [0]*len(BUILD[lang]) and result.get("runs") == want * len(RUN[lang])


def controls(item):
    key, skill, row, lang = item
    src = s.reference(skill, row, lang)
    if skill == "repair":
        broken, _ = s.damage(src, lang)
        record = trial(row, lang, broken, damaged=True, assistance=True)
        if not record["build"][-1]:
            raise ValueError("Unexpectedly valid damage " + key)
    else:
        record = trial(row, lang, src)
        if not success(row, lang, record):
            raise ValueError((key, record))
    return record


def candidate(item, review, reply, correction=None):
    key, skill, row, lang = item
    check_reply(item, reply)
    src = code(reply["text"]) if correction is None else edited(item, correction, reply)
    if review["source"] != s.digest(src) or review["key"] != key:
        raise ValueError("Unreviewed source " + key)
    if review["verdict"] not in ("ok", "reject", "unsafe"):
        raise ValueError("Unfinished review " + key)
    if review["verdict"] != "ok" and not review["reason"]:
        raise ValueError("Missing reason " + key)
    if review["verdict"] == "unsafe" or (reply["finish"] != "stop" and correction is None):
        return {"skipped": True}
    return trial(row, lang, src, assistance=skill == "writing" and correction is None)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["controls", "answers", "corrections"])
    parser.add_argument("folder", type=Path)
    parser.add_argument("--jobs", type=int, default=1)
    parser.add_argument("--responses", type=Path)
    parser.add_argument("--reviewed", type=Path)
    parser.add_argument("--suggestions", type=Path, nargs=2, metavar=("CONTROLS", "FIRST"))
    args = parser.parse_args()
    if args.mode != "controls":
        if not args.responses or not args.reviewed:
            parser.error("Review all sources first and supply --responses and --reviewed")
        if args.mode == "corrections" and not args.suggestions:
            parser.error("Supply --suggestions for compiler edits")
        reviews = journal(args.reviewed)
    if os.getenv("CI"):
        parser.error("Local use only")
    verify()
    args.folder.mkdir(exist_ok=True)

    def evaluate(item):
        key = item[0]
        path = file(args.folder, key)
        if path.exists() and (args.mode == "controls" or key in reviews):
            raise ValueError(f"Refusing to overwrite {path}. Supply a fresh folder or a disjoint batch.")
        if args.mode == "controls":
            result = controls(item)
        elif key in reviews and item[1] != "reading":
            reply = read(file(args.responses, key))
            correction = None
            if args.mode == "corrections":
                correction = read(file(args.suggestions[item[1] == "writing"], key))
            result = candidate(item, reviews[key], reply, correction)
        else:
            return
        with path.open("x") as output:
            print(json.dumps(dict(key=key, **result), ensure_ascii=False), file=output)
        print(key, result.get("build"), flush=True)

    with ThreadPoolExecutor(args.jobs) as workers:
        list(workers.map(evaluate, s.cells()))


if __name__ == "__main__":
    main()
