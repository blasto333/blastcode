"""Compare Blasto guides and look up whole-prompt totals from saved runs offline."""
import argparse
from collections import defaultdict
import hashlib
import json
from pathlib import Path
import re
import sys

BENCH = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(BENCH))
from archive_prompts import archived_bytes

LEGACY = {"results.json", "compiler-trial.json", "text-trial.json", "text-adapter.json"}
GUIDES = BENCH.parents[1] / "src/agent"
# Compare current guides with archived prose without invoking either compiler.
MAIN = re.compile(r"^\s*(?:function|fn)\s+main\s*\(", re.M)
LOG = r"\b(?:console\.log|print)\s*\("
FEATURES = {
    "text": (r"(?:\btext\.\w+|\.(?:trim|toLowerCase|toUpperCase|startsWith|endsWith|includes|"
             r"repeat|replaceAll|split|substr|stripPrefix|stripSuffix|chars|bytes))\s*\("),
    "multiple_prints": LOG + r"[\s\S]*" + LOG,
    "if": r"\bif\b",
    "loop": r"\b(?:for|while)\b",
    "helper": r"^\s*(?:function|fn)\s+(?!main\b)\w+(?:\.\w+)?\s*\(",
    "test": r"^\s*test(?:\s+|(?:\.each(?:Inclusive)?)?\()",
}
QUOTED = re.compile(r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'|//[^\n]*|`(?:\\.|[^`\\])*`')


def code_only(match):
    """Keep simple substitutions in templates, ignore literal labels and comments."""
    value = match.group()
    if value.startswith("`"):
        expressions = re.findall(r"(?<!\\)\$\{([^{}]*)\}", value)
        return " " + " ".join(QUOTED.sub(" ", expr) for expr in expressions) + " "
    return " "


def examples(text):
    """Read the guide conventions without interpreting the programs."""
    programs = []
    outputs = 0
    snippets = 0
    section = ""
    source = text.splitlines()
    lines = enumerate(source)
    for index, line in lines:
        tag = line.strip()
        if tag.startswith("#"):
            section = tag
        elif section == "## Library examples" and re.fullmatch(r"- `[^`]+`", tag):
            snippets += 1
        elif tag.startswith("```"):
            block = []
            for _, part in lines:
                if part.strip() == "```":
                    if tag == "```blasto":
                        programs.append("\n".join(block))
                    elif tag == "```output":
                        outputs += 1
                    break
                block.append(part)
        elif tag == "Example:" and index + 1 < len(source) and MAIN.match(source[index + 1]):
            # reading.txt has a program, named inputs and output in one paragraph.
            block = []
            for _, part in lines:
                if not part.strip():
                    break
                block.append(part)
            if "}" in block and "Output:" in block:
                end = block.index("}")
                if end < block.index("Output:") < len(block) - 1:
                    programs.append("\n".join(block[:end + 1]))
                    outputs += 1

    # Ignore words in quoted strings and line comments, including example output labels.
    code = [QUOTED.sub(code_only, program) for program in programs]
    code = [program for program in code if MAIN.search(program)]
    coverage = {key: sum(bool(re.search(pattern, program, re.M)) for program in code)
                for key, pattern in FEATURES.items()}
    return {"examples": len(code), "outputs": outputs, "library_snippets": snippets,
            "coverage": coverage}


def runs(archive, data):
    """Yield the guide hash, run name, model and metrics in each saved format."""
    model = data.get("model")
    if archive == "results.json":
        for suite, scores in data["suites"].items():
            for guide, digest in data["contexts"].items():
                score = scores[guide]
                yield digest, f"{suite}/{guide}", model, score["totals"], len(score["rows"])
    elif archive == "text-adapter.json":
        for study in ("transfer", "replay", "reading_replay"):
            trial = data[study]
            for variant in ("untuned", "lora"):
                yield trial["context_sha256"], f"{study}/{variant}", model, trial[variant], None
    else:
        if archive == "compiler-trial.json":
            model = data.get("base")
            placement = data["reading_input_placement"]
            config = placement["configuration"]
            for name, row in placement.items():
                if name != "configuration":
                    yield (config["guide_sha256"], f"reading_input_placement/{name}",
                           config.get("model"), row, sum(config["sizes"]))

        trials = data["trials"] if archive == "text-trial.json" else data["runs"]
        for name, row in trials.items():
            # Re-scoring the same replies on another compiler adds no new prompts.
            # print-results has only before/after pairs, so retain the before row.
            base, _, version = name.rpartition("-")
            if version in ("before", "after", "preview") and base in trials:
                continue
            if archive == "print-results.json" and version == "after":
                continue
            if archive == "header-results.json":
                model = data["models"].get(name.partition("-")[0])
            yield row.get("context_sha256"), name, model, row, row.get("total")


def archived_runs(bench):
    by_hash = defaultdict(list)
    for path in sorted(bench.glob("*.json")):
        if not path.name.endswith("-results.json") and path.name not in LEGACY:
            continue
        try:
            data = json.loads(path.read_bytes())
            for digest, name, model, row, tasks in runs(path.name, data):
                tokens = row.get("prompt_tokens")
                if not (digest and name and isinstance(model, str) and model.strip()):
                    continue
                if type(tokens) is not int or tokens < 0:
                    continue
                by_hash[digest].append({"archive": path.name, "run": name, "model": model,
                                        "tasks": tasks, "prompt_tokens": tokens})
        except (ValueError, KeyError, TypeError, AttributeError) as error:
            raise ValueError(f"Cannot read {path}: {error}") from error
    return by_hash


def compare(paths, bench=BENCH):
    archive = archived_runs(bench)
    guides = []
    files = paths or sorted(GUIDES.glob("*.txt"))
    distinct_names = len({p.name for p in files}) == len(files)
    for path in files:
        raw = archived_bytes(path)
        digest = hashlib.sha256(raw).hexdigest()
        text = raw.decode("utf-8")
        name = path.name if distinct_names else str(path)
        guides.append({"guide": name, "sha256": digest, "bytes": len(raw),
                       "lines": len(text.splitlines()), **examples(text),
                       "runs": archive.get(digest, [])})
    if not guides:
        raise ValueError(f"No guides found in {GUIDES}")
    return sorted(guides, key=lambda guide: (guide["bytes"], guide["guide"]))


def table(headers, rows):
    widths = [max(len(str(value)) for value in column) for column in zip(headers, *rows)]
    for row in [headers, *rows]:
        print("  ".join(f"{value:{width}}" for value, width in zip(row, widths)).rstrip())


def report(guides):
    print("Guide size and example coverage")
    table(["Guide", "Bytes", "Lines", "Examples", "Outputs", "Snippets", "Text", "2+ prints",
           "If", "Loop", "Helper", "Test"],
          [[g["guide"], g["bytes"], g["lines"], g["examples"], g["outputs"],
            g["library_snippets"], *g["coverage"].values()]
           for g in guides])
    print("\nArchived prompt tokens per run (all tasks, including the guide and requests)")
    rows = []
    for guide in guides:
        for run in guide["runs"]:
            tasks = run["tasks"] if run["tasks"] is not None else "-"
            rows.append([guide["guide"], run["prompt_tokens"], tasks,
                         run["model"], run["archive"], run["run"]])
        if not guide["runs"]:
            rows.append([guide["guide"], "unavailable", "-", "-", "-", "-"])
    table(["Guide", "Prompt tokens", "Tasks", "Model", "Archive", "Run"], rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("guides", nargs="*", type=Path, help="UTF-8 files (default: src/agent/*.txt)")
    parser.add_argument("--json", action="store_true", help="print guide metrics with matching runs as JSON")
    args = parser.parse_args()
    try:
        guides = compare(args.guides)
    except (OSError, ValueError) as error:
        parser.error(str(error))
    if args.json:
        print(json.dumps(guides, indent=2))
    else:
        report(guides)


if __name__ == "__main__":
    main()
