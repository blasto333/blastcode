"""Create a disposable var compiler tree and pair trusted exercise sources."""

import argparse
import io
from pathlib import Path
import re
import subprocess
import tarfile

SNAPSHOT = "900e0cbce6f309ec62406faf692cfc38e03b9f2a"
HERE = Path(__file__).resolve().parent


def prepare(dest):
    """Start from the exact measured tree, never the working directory."""
    archive = subprocess.check_output(
        ["git", "archive", SNAPSHOT], cwd=HERE.parents[2]
    )
    dest.mkdir()  # Never patch an existing tree.
    with tarfile.open(fileobj=io.BytesIO(archive)) as tree:
        tree.extractall(dest, filter="data")
    subprocess.run(
        ["patch", "--batch", "-F0", "-p1", "-i", HERE / "var.patch"],
        check=True, cwd=dest,
    )


# Only convert *trusted*, canonical exercise sources. Model replies always
# go straight to their own parser, never through this function.
TOKEN = re.compile(r'//[^\n]*|"""|"(?:[^"\\\r\n]|\\[nrt"\\])*"|[a-zA-Z_0-9]+|\S')
NAME = re.compile(r'[a-zA-Z_][a-zA-Z_0-9]*')


def _convert(source, old, new):
    tokens = [m for m in TOKEN.finditer(source) if not m[0].startswith("//")]
    words = [m[0] for m in tokens] + [""] * 3
    edits = []
    for i, token in enumerate(tokens):
        if token[0] in ('"', '"""'):
            raise ValueError("unsupported or unterminated string")
        if token[0] == "let" and words[i + 1] == "mut":
            if words[i - 1] == "if" or words[i + 2] in ("=", ":"):
                continue  # Guarded read, or an immutable local named mut.
            name = i + 2
        elif token[0] == "var" and NAME.fullmatch(words[i + 1]):
            if words[i - 1] == "for" and words[i + 1] == "in":
                continue
            name = i + 1
        else:
            continue
        if (words[i - 1] not in ("", "{", "}", ";")
                or not NAME.fullmatch(words[name]) or words[name + 1] not in ("=", ":")
                or source[token.start():tokens[name].start()] != old + " "):
            raise ValueError("ambiguous, mixed or noncanonical local declaration")
        edits.append(token.start())
    for start in reversed(edits):
        source = source[:start] + new + source[start + len(old):]
    return source


def to_var(source):
    return _convert(source, "let mut", "var")


def to_let_mut(source):
    return _convert(source, "var", "let mut")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path, help="new directory for the experiment")
    prepare(parser.parse_args().destination)
