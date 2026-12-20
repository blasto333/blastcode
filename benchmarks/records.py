"""Compare passing a product to a helper with passing only its price."""

import argparse
import os
from pathlib import Path
from statistics import median
import subprocess
from tempfile import TemporaryDirectory
from time import perf_counter_ns


EXE = ".exe" if os.name == "nt" else ""
CLI = Path(__file__).resolve().parents[1] / ("target/release/blasto" + EXE)


def build(cli, folder, label, parameter, price, argument):
    source = folder / (label + ".blasto")
    binary = folder / (label + EXE)
    source.write_text(f"""interface Product {{ name: string; price: u32; }}

function affordable({parameter}, budget: u32): boolean {{
    return {price} <= budget;
}}

function main(name: string, price: u32, limit: u32): void {{
    const item: Product = {{ name, price }};
    let count = 0;
    for (let budget = 0; budget < limit; budget++) {{
        if (affordable({argument}, budget)) {{
            count = count + 1;
        }}
    }}
    console.log(count);
}}
""", encoding="utf-8")
    subprocess.run([cli, "build", source, "--release", "-o", binary], check=True)
    return binary


def measure(binary, name, price=50_000, limit=100_000):
    cmd = [binary, name, str(price), str(limit)]
    start = perf_counter_ns()
    output = subprocess.check_output(cmd)
    elapsed = (perf_counter_ns() - start) / 1_000_000
    expected = str(max(0, limit - price)).encode()
    if output.splitlines() != [expected]:
        raise ValueError(f"{binary.name} returned {output!r}, expected {expected!r}")
    return elapsed


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", type=Path, default=CLI)
    parser.add_argument("--samples", type=int, default=31)
    args = parser.parse_args()
    if args.samples < 1:
        parser.error("--samples must be positive")

    with TemporaryDirectory() as tmp:
        folder = Path(tmp)
        cli = args.blasto.resolve()
        record = build(cli, folder, "record", "item: Product", "item.price", "item")
        price = build(cli, folder, "price", "price: u32", "price", "item.price")
        for binary in (record, price):
            measure(binary, "Tea", 4, 6)  # Only budgets 4 and 5 qualify.
        print(f"{cli} | {args.samples} samples | median process time including startup")
        for size in (4, 4096):
            times = {record: [], price: []}
            for trial in range(args.samples + 1):
                for binary in (times if trial % 2 else reversed(times)):
                    elapsed = measure(binary, "T" * size)
                    if trial:  # Discard one warm-up pair for each name length.
                        times[binary].append(elapsed)
            print(f"{size:4} bytes | product {median(times[record]):.3f} ms | "
                  f"price {median(times[price]):.3f} ms")


if __name__ == "__main__":
    main()
