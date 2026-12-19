"""Prepare a review file. Parsing TypeScript never executes the submitted source."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import trial
from score import source


def unique(pairs):
    obj = dict(pairs)
    if len(obj) != len(pairs):
        raise ValueError("duplicate JSON key")
    return obj


def decode(data):
    return [json.loads(line, object_pairs_hook=unique) for line in data.splitlines()]


def encode(rows):
    return b"".join((json.dumps(r) + "\n").encode() for r in rows)


def identity(row):
    return {k: row[k] for k in ("model", "arm", "id")}


def key(row):
    return row["model"], row["arm"], row["id"]


def valid(records):
    pins = json.loads(trial.PINS.read_bytes())["requests"]
    seen = set()
    for row in records:
        name = "/".join(row[k] for k in ("model", "arm", "skill", "id"))
        if name in seen or name not in pins or pins[name] != row["request"]:
            raise ValueError("unexpected or repeated request")
        seen.add(name)
        limit = trial.LIMITS[row["skill"]]
        if not (row["finish"] in ("stop", "length") and isinstance(row["text"], str)
                and len(row["text"].encode()) <= 8192
                and type(row["completion_tokens"]) is int and 0 <= row["completion_tokens"] <= limit
                and type(row["prompt_tokens"]) is int and 0 < row["prompt_tokens"] <= 4096 - limit
                and type(row["elapsed_ms"]) in (int, float) and 0 < row["elapsed_ms"] < 300_000):
            raise ValueError("invalid reply")
    if not records:
        raise ValueError("empty journal")


def lower(sources):
    script = """
        const lower = require('./lower.cjs');
        if (require("typescript").version !== "5.9.3") throw Error("Use TypeScript 5.9.3");
        const sources = JSON.parse(require("node:fs").readFileSync(0, "utf8"));
        console.log(JSON.stringify(sources.map(source => {
            try { return lower(source); }
            catch (error) {
                if (!(error instanceof SyntaxError)) throw error;
                return null;
            }
        })));
    """
    output = subprocess.check_output(["node", "-e", script], cwd=HERE, timeout=30,
                                     input=json.dumps(sources).encode())
    return json.loads(output)


def prepare(records):
    valid(records)
    translated = [source(r["text"]) for r in records if r["skill"] == "write"
                  and r["arm"] == "typed" and r["finish"] == "stop"]
    outputs = iter(lower(translated) if translated else [])
    rows = []
    for row in records:
        if row["skill"] != "write":
            continue
        code, error = source(row["text"]), None
        if row["finish"] != "stop":
            code, error = None, "unfinished"
        elif row["arm"] == "typed":
            code = next(outputs)
            if code is None:
                error = "dialect"
        rows.append(dict(**identity(row), sha256=trial.digest(row["text"].encode()),
                         code=code, error=error))
    if not rows:
        raise ValueError("expected writing replies")
    return rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("records", type=Path)
    args = parser.parse_args()
    if "CI" in os.environ or "GITHUB_ACTIONS" in os.environ:
        parser.error("review locally")
    trial.verify()
    sys.stdout.buffer.write(encode(prepare(decode(args.records.read_bytes()))))
