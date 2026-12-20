"""Check and time the same local market program through four release builds."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
from statistics import median
import subprocess
import tempfile
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
SOURCE = ROOT / "examples/market/main.blasto"
EXE = ".exe" if os.name == "nt" else ""
ORDERS = [125, 250, 375, 500, 625, 750]
FLAGS = {"native": [], "wasi": ["--target", "wasm32-wasip1"],
         "browser": ["--emit=browser", "--function", "apples"], "worker": ["--emit=worker"]}


def run(cmd):
    start = time.perf_counter_ns()
    output = subprocess.check_output(cmd, timeout=90)
    return output, (time.perf_counter_ns() - start) / 1_000_000


def verify(bags, output):
    if output.replace(b"\r\n", b"\n") != f"{ORDERS[bags - 1]}\n".encode():
        raise ValueError(f"Unexpected answer for quantity {bags}: {output!r}")


def measure(cli, tmp):
    stats = {name: {"build_ms": [], "process_ms": [], "loaded_ms": []} for name in FLAGS}
    commands = {}
    names = list(FLAGS)
    for i in range(4):
        for name in names[i:] + names[:i]:
            path = tmp / (str(i) + name + (EXE if name == "native" else ""))
            _, elapsed = run([cli, "build", SOURCE, "--release", *FLAGS[name], "-o", path])
            stats[name]["build_ms"].append(elapsed)
            files = path.rglob("*") if path.is_dir() else [path]
            stats[name]["bytes"] = sum(file.stat().st_size for file in files if file.is_file())
            if name == "native":
                commands[name] = [path]
            elif name == "wasi":
                commands[name] = ["node", "--no-warnings", ROOT / "tests/wasi.mjs", path]
            else:
                commands[name] = ["node", HERE / "host.mjs", name, path]

    # Warm up once. Rotate the first target for each order on subsequent passes.
    for i in range(5):
        for bags in range(1, 7):
            first = (i + bags) % len(names)
            for name in names[first:] + names[:first]:
                output, elapsed = run([*commands[name], str(bags)])
                verify(bags, output)
                if i:
                    stats[name]["process_ms"].append(elapsed)
    peak = tmp / "peak"
    if platform.system() == "Linux":
        run(["cc", HERE / "peak.c", "-o", peak])
    for name, cmd in commands.items():
        row = stats[name]
        row["peak_kib"] = None
        if peak.exists():
            probe = subprocess.run([peak, *cmd, "3"], timeout=90, check=True, capture_output=True)
            verify(3, probe.stdout)
            row["peak_kib"] = int(probe.stderr) or None
        if name in ("browser", "worker"):
            row["loaded_ms"] = json.loads(run([*cmd, "loaded"])[0])
        for key in ("build_ms", "process_ms", "loaded_ms"):
            row[key] = {"median": median(row[key]), "samples": row[key]} if row[key] else None
    return stats


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", type=Path, default=ROOT / ("target/release/blasto" + EXE))
    cli = parser.parse_args().blasto.resolve()
    cpu = platform.processor()
    if Path("/proc/cpuinfo").is_file():
        cpu = next((line.split(":", 1)[1].strip() for line in Path("/proc/cpuinfo").read_text().splitlines()
                    if line.startswith("model name")), cpu)
    host = {"system": platform.platform(), "cpu": cpu, "python": platform.python_version(),
            "blasto": run([cli, "--version"])[0].decode().strip(),
            "blasto_sha256": hashlib.sha256(cli.read_bytes()).hexdigest(),
            "rustc": run(["rustc", "-vV"])[0].decode().strip(),
            "node": run(["node", "--version"])[0].decode().strip()}
    with tempfile.TemporaryDirectory(prefix="market-") as directory:
        results = measure(cli, Path(directory))
    print(json.dumps({"host": host, "profile": "release", "cents": ORDERS, "targets": results}, indent=2))
