"""Compare the native pricing example and its generated helper with Rust."""

import argparse
import json
import math
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile
import time


HERE = Path(__file__).resolve().parent
EXAMPLE = HERE.parent / "examples/discount.blasto"
EXE = ".exe" if os.name == "nt" else ""
CLI = HERE.parent / ("target/release/blasto" + EXE)
FLAGS = ["--edition=2021", "-C", "overflow-checks=yes", "-O", "-C", "strip=debuginfo"]
AMOUNTS = [0, 1, 99, 100, 101, 4294967295]
CASES = [(c, p) for c in AMOUNTS for p in range(101)]
INPUT = "".join(f"{c} {p}\n" for c, p in CASES).encode()
# Independent oracle. Subtract the rounded-up discount from the original amount.
EXPECTED = [c - (c * p + 99) // 100 for c, p in CASES]
ROUNDS = 10_000


def run(cmd, data=None):
    start = time.perf_counter_ns()
    output = subprocess.check_output(cmd, input=data)
    ms = (time.perf_counter_ns() - start) / 1_000_000
    return output.decode().splitlines(), ms


def summary(samples):
    ordered = sorted(samples)
    return {"p50": ordered[math.ceil(len(samples) * .50) - 1],
            "p95": ordered[math.ceil(len(samples) * .95) - 1],
            "samples": samples}


def machine():
    cpu = platform.processor()
    if sys.platform == "linux" and Path("/proc/cpuinfo").is_file():
        lines = Path("/proc/cpuinfo").read_text().splitlines()
        cpu = next((line.split(":", 1)[1].strip() for line in lines
                    if line.startswith("model name")), cpu)
    return {"system": platform.system(), "release": platform.release(),
            "arch": platform.machine(), "cpu": cpu, "logical_cpus": os.cpu_count(),
            "python": platform.python_version(), "blasto": run([CLI, "--version"])[0][0],
            "rustc": run(["rustc", "-vV"])[0], "rustc_flags": FLAGS}


def measure(tmp, samples):
    results = {name: {"build_ms": [], "process_ms": [], "loop_ms": [], "peak_kib": 0}
               for name in ("blasto", "rust")}
    source = HERE / "reference.rs"
    binaries = {name: tmp / (name + EXE) for name in results}
    builds = {
        "blasto": [CLI, "build", EXAMPLE, "--release", "-o", binaries["blasto"]],
        "rust": ["rustc", source, *FLAGS, "-o", binaries["rust"]],
    }
    # Reverse the order on the second build. Neither run flushes system caches.
    for name in ("blasto", "rust", "rust", "blasto"):
        results[name]["build_ms"].append(run(builds[name])[1])

    drivers = {}
    for name, stats in results.items():
        stats["executable_bytes"] = binaries[name].stat().st_size
        work = tmp / (name + "-driver")
        work.mkdir()
        module = work / "pricing.rs"
        if name == "blasto":
            run([CLI, "build", EXAMPLE, "--emit=rust", "-o", module])
            helper = "f_due"
        else:
            module.write_bytes(source.read_bytes())
            helper = "due"
        # Leave the actual helper untouched and call it from an identical Rust loop.
        with module.open("a", encoding="utf-8") as file:
            file.write(f"\npub fn measure(c: u32, p: u8) -> u32 {{ {helper}(c, p) }}\n")
        driver = work / "driver.rs"
        driver.write_bytes((HERE / "driver.rs.template").read_bytes())
        drivers[name] = work / ("driver" + EXE)
        run(["rustc", driver, *FLAGS, "-A", "dead_code", "-o", drivers[name]])

    for trial in range(samples + 1):
        for name in (results if trial % 2 else reversed(results)):
            lines, process_ms = run([binaries[name]])
            if lines != ["50", "3000000000"]:
                raise ValueError(f"{name} example returned unexpected output")
            rows, _ = run([drivers[name], str(ROUNDS)], INPUT)
            total, nanos, peak = map(int, rows.pop().split())
            if list(map(int, rows)) != EXPECTED or total != sum(EXPECTED) * ROUNDS:
                raise ValueError(f"{name} failed pricing verification")
            if trial:  # Discard one warm-up pair.
                stats = results[name]
                stats["process_ms"].append(process_ms)
                stats["loop_ms"].append(nanos / 1_000_000)
                stats["peak_kib"] = max(stats["peak_kib"], peak)

    for stats in results.values():
        stats["peak_kib"] = stats["peak_kib"] or None
        for metric in ("process_ms", "loop_ms"):
            stats[metric] = summary(stats[metric])
        stats["cases_per_second"] = round(1000 * ROUNDS * len(CASES) / stats["loop_ms"]["p50"])
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--samples", type=int, default=31)
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    if args.samples < 1:
        parser.error("--samples must be positive")
    try:
        host = machine()
        with tempfile.TemporaryDirectory(prefix="blasto-pricing-") as directory:
            results = measure(Path(directory), args.samples)
    except (OSError, subprocess.SubprocessError, ValueError, IndexError) as error:
        if args.json:
            print(json.dumps({"schema": 1, "ok": False, "error": str(error)}))
        else:
            print(error, file=sys.stderr)
        return 1
    if args.json:
        print(json.dumps({"schema": 1, "ok": True, "workload": "pricing",
                          "machine": host, "amounts": AMOUNTS,
                          "percent_range": [0, 100], "cases": len(CASES), "rounds": ROUNDS,
                          "samples": args.samples, "results": results}))
    else:
        print(host["blasto"], "|", host["rustc"][0], "|", host["arch"], host["cpu"])
        print(f"{len(CASES)} prices verified. {args.samples} samples, {ROUNDS:,} rounds per loop.")
        print("         Builds (ms)     Process p50/p95 (ms)   Loop p50/p95 (ms)    Driver peak (KiB)")
        for name, stats in results.items():
            build1, build2 = stats["build_ms"]
            proc, loop = stats["process_ms"], stats["loop_ms"]
            print(f"{name:<8} {build1:>6.1f}/{build2:<6.1f}   "
                  f"{proc['p50']:>8.3f}/{proc['p95']:<8.3f}      "
                  f"{loop['p50']:>6.3f}/{loop['p95']:<6.3f}      {stats['peak_kib'] or 'n/a'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
