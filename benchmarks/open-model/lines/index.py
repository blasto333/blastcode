"""Rebuild a compact index from the live CLI. Never open a model-selected path."""
import json
from pathlib import Path
import re
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent


def build(cli, tasks):
    result = {}
    with tempfile.TemporaryDirectory() as home:
        folder = Path(home) / "examples"
        folder.mkdir()
        for task in tasks:
            if not re.fullmatch(r"[a-z][a-z0-9-]{1,50}", task["id"]):
                raise ValueError("Unexpected task name")
            (folder / (task["id"] + ".blasto")).write_bytes(task["source"].encode())
        command = [cli.resolve(), "map", folder, "--json"]

        def call(*args):
            data = json.loads(subprocess.check_output([*command, *args], env={"HOME": home}, timeout=30))
            if data["ok"] is not True or data.get("skipped") or data["files"] != len(tasks):
                raise ValueError("Incomplete project map")
            return data

        live = call()
        call("--save")
        if call("--check")["checked"] is not True:
            raise ValueError("Unverified snapshot")
        saved = json.loads((folder / "blasto-map.json").read_bytes())
        for mapping in (live, saved):
            entries = {item["file"]: item["signature"] for item in mapping["matches"]
                       if item["name"] == "main" and item["kind"] == "function"}
            if len(entries) != len(tasks) or result and entries != result:
                raise ValueError("Mismatched signatures")
            result = entries
    return result


if __name__ == "__main__":
    import sys
    tasks = json.loads((HERE / "read.json").read_bytes())
    print(json.dumps(build(Path(sys.argv[1]), tasks), sort_keys=True, indent=2))
