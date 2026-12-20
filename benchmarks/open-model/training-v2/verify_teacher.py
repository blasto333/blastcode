"""Filter numeric teacher proposals. Only the bundled SDK's isolated test mode executes code."""
import base64
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import diversity
from curriculum import COUNTS, LESSONS, plan

# A single job output may re-enter the next job as one environment variable.
# Only forward the accepted helper source. Recreate main and test cases locally.
MAX_ENCODED = 110_000
GENERATED = HERE / "generated"


def require(ok):
    if not ok:
        raise ValueError("Invalid training batch")


def unique(items):
    values = dict(items)
    require(len(values) == len(items))
    return values


def decode(encoded):
    require(isinstance(encoded, str) and 0 < len(encoded) <= MAX_ENCODED)
    return json.loads(base64.b64decode(encoded, validate=True).decode(), object_pairs_hook=unique)


def prepare(key, helper):
    require(isinstance(key, str) and key in LESSONS)
    return training_row(LESSONS[key], helper)


def training_row(lesson, helper):
    """Combine a trusted lesson with a single checked function."""
    key = lesson["id"]
    header = lesson["header"]
    require(isinstance(helper, str) and len(helper) <= 2048 and helper.isascii())
    helper = helper.removesuffix("\n")
    require(helper.startswith(header + "\n") and helper.endswith("\n}"))
    body = helper[len(header):-1]
    require(body.strip() and re.fullmatch(r"[a-zA-Z0-9_ \n\t+*/%<>=!&|.:;,(){}-]+", body))
    require("//" not in body and "/*" not in body and "::" not in body)
    require(not re.search(r"\b(fn|test|main|record|print|fail|while|stdin|import)\b", body))
    require(not (set(re.findall(r"(\w+)\s*\(", body)) - {"if", "in", "else"}))
    depth = 0
    for ch in body:
        depth += (ch == "{") - (ch == "}")
        require(0 <= depth <= 12)
    require(depth == 0)
    # A proposal can supply only the helper. Everything else is reconstructed.
    params = header.split("(", 1)[1].split(")")[0]
    names = [p.split(":")[0] for p in params.split(", ")]
    main = f"fn main({params}) {{\n    print({key}({', '.join(names)}))\n}}\n"
    cases = [([str(v) for v in inputs], str(answer)) for inputs, answer in lesson["cases"]]
    task = (f"Read {', '.join(names)} in order as u32. Write and call {key} from main. "
            + lesson["task"] + " Print only the result.")
    return dict(id=key, kind="write", task=task, source=helper + "\n\n" + main,
                cases=[[args, want] for args, want in cases])


def previous():
    rows = []
    from export_pool import inputs
    for origin, path in inputs(diversity.ROOT):
        if origin == "generated":
            continue
        name = path.relative_to(diversity.ROOT).as_posix()
        rows.extend(diversity.load(diversity.ROOT / name, name))
    require(not GENERATED.is_symlink())
    for file in sorted(GENERATED.glob("*.json")):
        require(not file.is_symlink() and file.is_file())
        rows.extend(diversity.load(file, file.stem))
    return {row.shape for row in rows}


def new_shape(row, seen):
    require(not os.path.lexists(GENERATED / (row["id"] + ".json")))
    key = diversity.shape(row["source"])
    require(key not in seen)
    return key


def validate_verified(encoded):
    """Recheck data without compiling or executing anything in the writer job."""
    batch = decode(encoded)
    require(isinstance(batch, dict) and batch.keys() == {"verified"})
    helpers = batch["verified"]
    require(isinstance(helpers, list) and 1 <= len(helpers) <= max(COUNTS))
    rows = []
    for item in helpers:
        require(isinstance(item, dict) and item.keys() == {"id", "source"})
        rows.append(prepare(item["id"], item["source"]))
    ids, seen = set(), previous()
    for row in rows:
        require(row["id"] not in ids)
        ids.add(row["id"])
        seen.add(new_shape(row, seen))
    return rows


def isolated(sdk, row):
    calls = "".join(f"test {row['id']}({', '.join(args)}) == {want}\n"
                    for args, want in row["cases"])
    with tempfile.TemporaryDirectory() as folder:
        source = Path(folder) / "training.blasto"
        source.write_text(row["source"] + "\n" + calls, encoding="ascii")
        for target in ([], ["--target", "wasm32-wasip1"]):
            result = subprocess.run([sdk, "test", source, "--json", "--isolate", *target],
                                    stdin=subprocess.DEVNULL, capture_output=True, timeout=130,
                                    env={"PATH": os.environ["PATH"], "HOME": folder}, cwd=folder)
            try:
                report = json.loads(result.stdout)
            except ValueError:
                raise RuntimeError("Missing SDK result") from None
            if not isinstance(report, dict) or report.get("code") in {"isolation", "toolchain", "stale"}:
                raise RuntimeError("Check Docker and the SDK")
            if result.returncode or result.stderr:
                return False
            if report != dict(schema=1, ok=True, tests=len(row["cases"]), failures=[]):
                return False
    return True


def verify(sdk, batch):
    require(isinstance(batch, dict) and batch.keys() == {"programs"})
    programs = batch["programs"]
    require(isinstance(programs, list) and 1 <= len(programs) <= max(COUNTS))
    # Check the entire batch before starting a container.
    declared = set()
    for item in programs:
        require(isinstance(item, dict) and item.keys() == {"id", "source"})
        key = item["id"]
        require(isinstance(key, str) and key in LESSONS and key not in declared)
        declared.add(key)
    seen, verified = previous(), []
    for item in programs:
        key = item["id"]
        try:
            row = prepare(key, item["source"])
            shape = new_shape(row, seen)
        except ValueError:
            print(f"{key} skipped by the structure or duplicate checks.")
            continue
        if isolated(sdk, row):
            verified.append(row)
            seen.add(shape)
            print(f"{key} passed {len(row['cases'])} cases on both targets.")
        else:
            print(f"{key} failed compilation or tests.")
    return verified


def main():
    sdk = Path(sys.argv[1]).resolve(strict=True)
    batch = decode(os.environ["BATCH"])
    if "LESSON_COUNT" in os.environ:
        selected, _ = plan(int(os.environ["LESSON_COUNT"]), int(os.environ["LESSON_START"]), GENERATED)
        programs = batch.get("programs") if isinstance(batch, dict) else None
        require(isinstance(programs, list) and all(isinstance(row, dict) for row in programs))
        require(len(programs) == len(selected) or 0 < len(programs) < len(selected) and len(programs) % 8 == 0)
        require([item.get("id") for item in programs] == [r["id"] for r in selected[:len(programs)]])
    rows = verify(sdk, batch)
    if not rows:
        raise SystemExit("No usable training programs. Nothing will be saved.")
    accepted = {row["id"] for row in rows}
    helpers = [item for item in batch["programs"] if item["id"] in accepted]
    payload = json.dumps({"verified": helpers}, separators=(",", ":")).encode()
    encoded = base64.b64encode(payload).decode()
    require(validate_verified(encoded) == rows)
    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="ascii") as out:
        print("verified=" + encoded, file=out)
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="ascii") as out:
            print(f"Verified {len(rows)} of {len(batch['programs'])} proposed programs on both targets. "
                  "Only passing programs go to the draft. No model was trained.", file=out)


if __name__ == "__main__":
    try:
        main()
    except (RuntimeError, ValueError, RecursionError, OSError, subprocess.SubprocessError):
        raise SystemExit("Verification stopped. Check the lesson data, SDK and Docker.") from None
