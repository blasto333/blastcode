"""Check the paired exercise sources and damaged copies without any model."""

import argparse
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import study
import variant


def reject(cli, source, damaged):
    # Only fixed data and a deterministic deletion, never a generated reply.
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "main.blasto"
        path.write_text(source)
        run = subprocess.run([cli, "check", path, "--json"], cwd=folder,
                             capture_output=True, stdin=subprocess.DEVNULL, timeout=20)
        data = json.loads(run.stdout)
        if run.returncode != 1 or data["ok"] or path.read_text() != source:
            raise ValueError(f"Expected rejection of {source}")
        if damaged:
            if data["code"] != "compile" or "immutable" not in data["message"]:
                raise ValueError(data)
        elif data["code"] != "parse":
            raise ValueError(data)


def check(pair, compilers):
    skill, item, original = pair
    if "source" not in original:
        return
    for index, arm in enumerate(study.ARMS):
        task = study.paired(skill, item, original, arm)
        cli = compilers[index]
        if skill == "repair":
            reject(cli, task["broken"], True)
            continue
        if skill == "write" and arm == "var":
            task["source"] = variant.to_var(original["source"])
        reject(compilers[1-index], task["source"], False)
        result = score.reference(cli, task)
        if not result["success"]:
            raise ValueError((item, arm, result))
        print(study.key(skill, item), arm, result["passed"], flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("compilers", nargs=2, type=Path, metavar="CLI")
    args = parser.parse_args()
    study.verify()
    with ThreadPoolExecutor(max_workers=2) as pool:
        list(pool.map(lambda pair: check(pair, [cli.resolve() for cli in args.compilers]),
                      study.tasks()))
    print("All available references passed on both targets. Wrong spellings and damaged copies rejected.")
