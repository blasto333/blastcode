"""Print two matched Blasto writing prompts as JSON, without contacting a model."""

import argparse
import hashlib
import json
from pathlib import Path
import sys


HERE = Path(__file__).resolve().parent
INSTRUCTION = (
    "Write a complete Blasto program in a single .blasto file. "
    "Return only source code, without Markdown or explanation. "
)


def prompt(guide, task):
    text = (HERE / f"{guide}.md").read_text(encoding="utf-8")
    data = text.encode("utf-8")
    return {
        "guide_bytes": len(data),
        "guide_sha256": hashlib.sha256(data).hexdigest(),
        "messages": [
            {"role": "system", "content": text},
            {"role": "user", "content": INSTRUCTION + task},
        ],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--task", help="one writing request (default: UTF-8 standard input)")
    task = parser.parse_args().task
    if task is None:
        task = sys.stdin.buffer.read().decode("utf-8")
    if not task.strip():
        parser.error("supply a nonempty request with --task or on standard input")

    pair = {name: prompt(name, task) for name in ("direct", "typescript")}
    print(json.dumps(pair, indent=2))


if __name__ == "__main__":
    main()
