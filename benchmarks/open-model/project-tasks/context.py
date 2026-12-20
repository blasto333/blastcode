"""Read a flat Blasto project. The three navigation modes share one file list."""
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import tempfile


def _regular(info):
    return stat.S_ISREG(info.st_mode) and info.st_nlink == 1


def _names(root):
    if root.is_symlink() or not root.is_dir():
        raise ValueError("Expected a project directory")
    return sorted(p.name for p in root.iterdir()
                  if re.fullmatch(r"[A-Za-z0-9_][A-Za-z0-9_.-]*\.blasto", p.name)
                  and _regular(p.lstat()))


def _read(path, limit):
    if not _regular(path.lstat()):
        raise ValueError("Expected a regular file without links")
    # Check the opened file too, in case it changed after the directory listing.
    flags = os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0) | getattr(os, "O_NONBLOCK", 0)
    with os.fdopen(os.open(path, flags), "rb") as stream:
        if not _regular(os.fstat(stream.fileno())):
            raise ValueError("Not a regular file")
        data = stream.read(limit + 1)
    if len(data) > limit:
        raise ValueError("Project file exceeds byte limit")
    return data.decode("utf-8")


def open_file(root: Path, selection: str) -> str:
    """Only a single, exact filename from the same inventory used by index is valid."""
    name = selection.strip()
    if name not in _names(root):
        raise ValueError("Select one listed Blasto filename")
    return _read(root / name, 8192)


def _map(root, cli, *options):
    if cli is None:
        raise ValueError("A Blasto CLI is required")
    with tempfile.TemporaryDirectory() as home:
        proc = subprocess.run([str(cli.resolve()), "map", str(root.resolve()), *options, "--json"],
                              env={"HOME": home}, stdin=subprocess.DEVNULL,
                              capture_output=True, timeout=30)
    if proc.returncode:
        raise ValueError("Blasto map failed or the saved map is stale")
    return json.loads(proc.stdout)


def _validate(data, names):
    if (data.get("schema") != "blasto.map.v1" or data.get("ok") is not True
            or data.get("files") != len(names)):
        raise ValueError("Invalid or incomplete project map")


def check(root: Path, cli: Path) -> None:
    """Preflight the saved snapshot, including its revision and checksum."""
    names = _names(root)
    data = _map(root, cli, "--check")
    _validate(data, names)
    if data.get("checked") is not True:
        raise ValueError("Project map was not verified")


# Only render signatures from the project's simple typed helpers. Never send
# comments, defaults or additional lines from a stored map as signatures.
_IDENT = r"[A-Za-z_][A-Za-z0-9_]*"
_TYPE = rf"{_IDENT}(?:\[\])*"
_ARG = rf"{_IDENT}: {_TYPE}"
_SIGNATURE = re.compile(rf"function ({_IDENT}(?:\.{_IDENT})*)\((?:{_ARG}(?:, {_ARG})*)?\): {_TYPE}")


def index(root: Path, mode: str, cli: Path | None = None) -> str:
    names = _names(root)
    if mode == "files":
        return "\n".join(names)
    if mode == "saved":
        data = json.loads(_read(root / "blasto-map.json", 1 << 20))
    elif mode == "cli":
        data = _map(root, cli)
    else:
        raise ValueError("Unknown project navigation mode")
    _validate(data, names)
    matches = data["matches"]
    if data["skipped"] or {m["file"] for m in matches} != set(names):
        raise ValueError("Skipped or mismatched project files")

    helpers = {name: [] for name in names}
    for match in matches:
        if match["kind"] != "function" or match["name"] == "main":
            continue
        signature = match["signature"]
        parsed = _SIGNATURE.fullmatch(signature)
        if not parsed or parsed[1] != match["name"]:
            raise ValueError("Invalid helper signature")
        helpers[match["file"]].append(signature)
    return "\n".join(" | ".join([name, *sorted(items)]) for name, items in helpers.items())
