"""Optionally check boundaries in the pinned, trusted corpus with the stock CLI.

This only invokes check. It never loads model replies or executes any programs.
"""
import argparse
from collections import Counter
import json
from pathlib import Path
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from experiment import frozen, render, select


def check(cli, path, source, expected):
    path.write_bytes(source.encode())
    p = subprocess.run([cli, "check", path, "--json"], timeout=20, capture_output=True)
    result = json.loads(p.stdout)
    if (p.returncode != int(not expected) or result["ok"] != expected
            or not expected and result.get("code") != "parse"):
        raise ValueError(source, result)


def audit(cli, path):
    frozen()
    counts = Counter()
    for row in select()[0]:
        original = row["source"]
        stock = render(original, "semicolon")
        newline = render(original, "newline")
        check(cli, path, original, True)
        check(cli, path, newline, False)
        counts["pairs"] += 1
        if stock != original:
            counts["normalized"] += 1
            check(cli, path, stock, True)
        # Independent of the experimental lexer. The selected references only
        # have semicolons at the physical ends of simple statement lines.
        lines = original.split("\n")
        for i, (line, canon, alt) in enumerate(zip(lines, stock.split("\n"), newline.split("\n"), strict=True)):
            if line == canon == alt:
                continue
            if line != alt + ";" or canon not in (line, alt):
                raise ValueError("unexpected rewrite")
            optional = canon == alt
            if optional and not (alt.lstrip().startswith("print(") and lines[i + 1].lstrip().startswith("}")):
                raise ValueError("unexpected optional terminator")
            modified = lines.copy()
            modified[i] = alt
            check(cli, path, "\n".join(modified), optional)
            counts["optional" if optional else "required"] += 1
    return dict(counts)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", required=True, type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as work:
        print(audit(args.blasto.resolve(), Path(work) / "ref.blasto"))
