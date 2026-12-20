"""Recheck reviewed adapter writing attempts in disposable Linux sandboxes."""
import argparse
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from paired import bench, CONFIG, MODEL, fingerprint
from validate_pair import bind
from study import load


def reviewed(journal, digest):
    data = journal.read_bytes()
    if len(data) >= 16_000_000 or bench.infer.digest(data) != digest:
        raise ValueError("The answer file differs from the reviewed one")
    batch = json.loads(data, object_pairs_hook=bench.report.unique)
    if batch["label"] != MODEL or batch["config"] != CONFIG or fingerprint() != load("pair-design.json"):
        raise ValueError("Incorrect adapter comparison")
    return bench.validated(batch)


def score(command, pairs, approved, output):
    output.mkdir()
    bench.controls(command, pairs)
    runs, edits = bench.scoring(pairs, command, approved)
    if edits:
        raw = bench.encode(edits)
        (output / "suggestions.json").write_bytes(raw)
        print("Suggested copies SHA-256", bench.infer.digest(raw))
    (output / "observations.json").write_bytes(bench.encode(runs))
    report = bench.metrics.summarize([r for r, _ in pairs], runs)
    print(bench.metrics.markdown(report))
    if edits and not approved:
        print("Inspect suggestions.json before rescoring with --edits.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("journal", type=Path, help="Reviewed base.json or adapter.json")
    parser.add_argument("--run", required=True, help="Shared numeric run ID for these local observations")
    parser.add_argument("--reviewed", required=True, help="SHA-256 of the reviewed answers")
    parser.add_argument("--edits", help="SHA-256 after separately reviewing suggestions.json")
    parser.add_argument("--seed", default="0", help="Use 0 for the fixed cases or 1 to 999999 for replacements")
    parser.add_argument("--blasto", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    opts = parser.parse_args()
    if (opts.journal.name not in ("base.json", "adapter.json") or
            not opts.run.isascii() or not opts.run.isdigit() or opts.run.startswith("0") or len(opts.run) > 19):
        parser.error("Expected base.json or adapter.json and a positive run ID")
    rows = reviewed(opts.journal, opts.reviewed)
    rows = bench.scoring_inputs(rows, "lines", opts.seed)
    score(bench.replay.sandbox(opts.blasto), rows, opts.edits, opts.out)
    metadata = dict(run_id=opts.run, model=MODEL, source=opts.journal.stem, reviewed=opts.reviewed)
    if opts.seed != "0":
        metadata["seed"] = opts.seed
    bind(metadata, opts.out, opts.edits)
