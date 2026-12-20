"""Measure a single blasto map lookup with an empty, unchanged or edited project map."""
import argparse
import json
import os
from pathlib import Path
from statistics import median
import subprocess
import tempfile
from time import perf_counter_ns


def write_file(project, index, amount):
    source = (f"function add_{index}(n: u32): u32 {{ return n + {amount}; }}\n"
              f"function main(): void {{ console.log(add_{index}(3)); }}\n")
    (project / f"item{index}.blasto").write_bytes(source.encode())


def sample(cli, count, timings):
    with tempfile.TemporaryDirectory() as temp:
        home = Path(temp).resolve()
        project = home / "project"
        project.mkdir()
        for index in range(count):
            write_file(project, index, 1)
        env = dict(os.environ, HOME=str(home), USERPROFILE=str(home))
        command = [cli, "map", ".", "--find", "add_0", "--json"]
        baseline = None
        for phase, expected in (("cold", count), ("warm", 0), ("edited", 1)):
            if phase == "edited":
                write_file(project, 1, 2)  # Same size, different content in a sibling.
            start = perf_counter_ns()
            result = subprocess.run(command, cwd=project, env=env, stdout=subprocess.PIPE, check=True)
            elapsed = perf_counter_ns() - start
            report = json.loads(result.stdout)
            if (report["schema"] != "blasto.map.v1" or report["ok"] is not True
                    or report["files"] != count or report["skipped"]
                    or report.pop("refreshed") != expected):
                raise ValueError(f"Unexpected {phase} map report: {result.stdout!r}")
            match, = report["matches"]
            if (match["name"] != "add_0" or match["file"] != "item0.blasto"
                    or match["signature"] != "function add_0(n: u32): u32"):
                raise ValueError(f"Unexpected {phase} match: {match}")
            if baseline is None:
                baseline = report
            elif report != baseline:
                raise ValueError(f"Lookup changed during {phase} measurement")
            timings[phase].append(elapsed)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", type=Path, default=Path("target/release/blasto"))
    parser.add_argument("--files", type=int, default=100)
    parser.add_argument("--samples", type=int, default=9)
    args = parser.parse_args()
    if not 2 <= args.files <= 4096 or args.samples < 1:
        parser.error("choose 2 to 4096 files and at least one sample")
    cli = args.blasto.resolve(strict=True)
    timings = {"cold": [], "warm": [], "edited": []}
    for _ in range(args.samples):
        sample(cli, args.files, timings)
    print(f"{args.files} files, {args.samples} samples per lookup")
    print("Median command time includes process startup and output capture. OS caches were not cleared.")
    for phase, label in (("cold", "Empty map cache"), ("warm", "Unchanged map"),
                         ("edited", "One sibling edited")):
        print(f"{label:<20} {median(timings[phase]) / 1_000_000:.3f} ms")


if __name__ == "__main__":
    main()
