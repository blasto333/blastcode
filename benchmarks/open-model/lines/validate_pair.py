"""Stage exactly one manually reviewed writing journal. Never load an adapter or run a reply."""
import json
import os
from pathlib import Path
import re
import stat
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import paired
from paired import bench

require = bench.require


def inventory(folder, names):
    # Do not traverse a directory link, including a link at the artifact root.
    require(stat.S_ISDIR(folder.lstat().st_mode), "expected a directory")
    require({p.name for p in folder.iterdir()} == set(names), "unexpected artifact contents")
    for name in names:
        info = (folder / name).lstat()
        if name == "comparison":
            inventory(folder / name, ["base.json", "adapter.json", "summary.json"])
        else:
            require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1, "expected a regular file")


def read(path, limit):
    with path.open("rb") as stream:
        raw = stream.read(limit)
    require(len(raw) < limit, "artifact size")
    return raw


def stage(folder, dest, source, model, reviewed, run):
    require(re.fullmatch(r"[1-9][0-9]{0,18}", run), "source run")
    if source == "benchmark":
        inventory(folder, ["answers.json", "summary.json"])
        path = folder / "answers.json"
    else:
        require(source in ("base", "adapter") and model == paired.MODEL, "comparison selection")
        inventory(folder, ["comparison", "reader.gguf", "versions.txt", "training.log", "SHA256SUMS"])
        path = folder / "comparison" / f"{source}.json"
        entries = read(folder / "SHA256SUMS", 4096).decode("ascii").splitlines()
        expected = [line for line in entries if line.endswith("  " + path.relative_to(folder).as_posix())]
        require(expected == [f"{reviewed}  comparison/{source}.json"], "reviewed comparison file")
        require(paired.fingerprint() == paired.study.load("pair-design.json"), "comparison design")

    raw = read(path, 16_000_000)
    require(bench.infer.digest(raw) == reviewed, "reviewed answer digest")
    data = json.loads(raw, object_pairs_hook=bench.report.unique)
    require(data["label"] == model, "selected model")
    if source != "benchmark":
        require(data["config"] == paired.CONFIG, "comparison settings")
    bench.validated(data)
    # Create a new directory and preserve the exact reviewed bytes for bench.py.
    dest.mkdir()
    metadata = dict(run_id=run, model=model, source=source, reviewed=reviewed)
    (dest / "source.json").write_bytes(bench.encode(metadata))
    (dest / "answers.json").write_bytes(raw)


def bind(metadata, directory, approved):
    # The first pass may contain suggestions that have not been reviewed yet.
    if approved:
        path = directory / "suggestions.json"
        require(bench.infer.digest(read(path, 16_000_000)) == approved, "suggestions digest")
    results = read(directory / "observations.json", 32_000_000)
    data = dict(metadata, edits=approved or "", observations=bench.infer.digest(results))
    with (directory / "source.json").open("xb") as stream:
        stream.write(bench.encode(data))


if __name__ == "__main__" and sys.argv[1:] == ["bind"]:
    metadata = json.loads(Path("review-input/source.json").read_bytes())
    bind(metadata, Path("benchmark-output"), os.environ.get("EDIT_DIGEST"))
elif __name__ == "__main__":
    stage(Path("score-source"), Path("review-input"), os.environ["SOURCE"], os.environ["LABEL"],
          os.environ["REVIEWED"], os.environ["SOURCE_RUN"])
