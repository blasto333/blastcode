"""One Blasto source file inside a disposable namespace created by replay.py."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

FILE = Path("main.blasto")
WASI = ["--target", "wasm32-wasip1"]
NODE_FLAGS = ["--no-warnings", "--disable-wasm-trap-handler", "--max-old-space-size=128"]


def compiler(action, *flags):
    command = ["prlimit", f"--as={4096 << 20}", "--cpu=20", "--", "blasto", action, FILE, *flags]
    if action == "build":
        # A failed link after a successful check can indicate a broken toolchain.
        subprocess.run(command, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                       timeout=25, check=True)
        return
    proc = subprocess.run([*command, "--json"], stdin=subprocess.DEVNULL,
                          stdout=subprocess.PIPE, timeout=25)
    info = json.loads(proc.stdout)
    if proc.returncode != (0 if info["ok"] else 1):
        raise RuntimeError("unexpected compiler status")
    if not info["ok"]:
        allowed = {"parse", "compile"} if action == "check" else set()
        if action == "test":
            allowed = {"no_tests", "parse", "compile", "runtime"}
            if "failures" in info:
                return info
        if info.get("code") not in allowed:
            raise RuntimeError(info)
    return info


def execute(program, args):
    limits = ["prlimit", f"--as={1536 << 20}", "--cpu=3", "--fsize=65536", "--"]
    with tempfile.TemporaryFile() as output:
        try:
            proc = subprocess.run(limits + program + args, stdin=subprocess.DEVNULL, stdout=output,
                                  stderr=subprocess.DEVNULL, timeout=4)
        except subprocess.TimeoutExpired:
            return [124, ""]
        output.seek(0)
        raw = output.read(4097)
        if len(raw) > 4096:
            return [125, ""]
        return [proc.returncode, raw.decode(errors="surrogateescape")]


def inline_tests():
    native = compiler("test")
    if native.get("code") == "no_tests":
        return True
    # Blasto invokes Node itself for inline tests. Keep the WASM address reservation
    # under the same limits as the external driver, even after Blasto clears the env.
    wrapper = Path("bin/node")
    wrapper.parent.mkdir()
    wrapper.write_text("#!/bin/sh\nexec /tools/node " + " ".join(NODE_FLAGS) + ' "$@"\n')
    wrapper.chmod(0o700)
    os.environ["PATH"] = "/tmp/bin:" + os.environ["PATH"]
    wasi = compiler("test", *WASI)
    return native["ok"] and wasi["ok"]


def run(mode, source, inputs):
    if mode not in ("first", "suggest", "verify", "measure") or len(source.encode()) > 8192:
        raise ValueError("unexpected mode or excessive source")
    FILE.write_bytes(source.encode())
    check = compiler("check")
    if not check["ok"]:
        edits = None
        if mode in ("first", "suggest"):
            edits = compiler("check", "--suggest").get("edits")
        result = dict(error=check["code"], edits=edits)
        if mode == "measure":
            result.update(native_ms=None, wasi_ms=None)
        return result
    if mode == "suggest":
        return dict(error=None)

    docs = compiler("doc")
    signature = next(f["signature"] for f in docs["functions"] if f["name"] == "main")
    arguments = signature.split("(", 1)[1].split(")", 1)[0]
    fields = [arg.split(":", 1) for arg in arguments.split(",") if arg.strip()]
    compiler("build", "-o", "program")
    compiler("build", *WASI, "-o", "program.wasm")
    node = ["/tools/node", *NODE_FLAGS]
    version = subprocess.check_output(node + ["--version"], timeout=5)
    if int(version.split(b".")[0].removeprefix(b"v")) < 22:
        raise RuntimeError("WASI requires Node.js 22 or newer")
    result = dict(error=None, names=[name.strip() for name, _ in fields],
                  params=[param.strip() for _, param in fields], tests=inline_tests())
    for target, program in (("native", ["./program"]), ("wasi", node + ["/wasi.mjs", "program.wasm"])):
        if mode == "measure":
            start = time.monotonic_ns()
        result[target] = [execute(program, args) for args in inputs]
        if mode == "measure":
            result[target + "_ms"] = round((time.monotonic_ns() - start) / 1_000_000) if inputs else None
    return result


if __name__ == "__main__":
    if (Path(__file__) != Path("/worker.py") or os.getcwd() != "/tmp"
            or "CI" in os.environ or "GITHUB_ACTIONS" in os.environ):
        raise SystemExit("use replay.py in an offline sandbox")
    print(json.dumps(run(**json.load(sys.stdin))))
