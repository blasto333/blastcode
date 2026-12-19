"""Run one reviewed program inside the experiment's disposable Linux sandbox."""
import json
from pathlib import Path
import subprocess
import sys


def call(*args):
    return subprocess.run(args, stdin=subprocess.DEVNULL, capture_output=True, timeout=20)


def run(source, cases):
    path = Path("main.blasto")
    path.write_text(source, encoding="utf-8")
    builds = {}
    for name, flags in (("native", []), ("wasi", ["--target", "wasm32-wasip1"])):
        built = call("blasto", "build", path, *flags, "-o", name)
        if built.returncode:
            diagnostic = json.loads(call("blasto", "check", path, "--json").stdout)
            if diagnostic.get("ok"):
                raise RuntimeError(built.stderr.decode(errors="replace")[:3000])
            builds[name] = {"error": diagnostic["code"]}
            continue
        program = ["./native"] if name == "native" else ["node", "--no-warnings", "/wasi.mjs", name]
        outputs = []
        for args in cases:
            result = call(*program, *args)
            outputs.append([result.returncode, result.stdout.decode("utf-8")])
        tests = json.loads(call("blasto", "test", path, *flags, "--json").stdout)
        if tests.get("code") != "no_tests":
            raise ValueError("Unexpected inline test in the reviewed sample")
        builds[name] = {"outputs": outputs}
    if "outputs" in builds["native"] and "outputs" in builds["wasi"]:
        docs = json.loads(call("blasto", "doc", path, "--json").stdout)
        builds["functions"] = {fn["name"]: fn["signature"] for fn in docs["functions"]}
    return builds


if __name__ == "__main__":
    print(json.dumps(run(**json.load(sys.stdin))))
