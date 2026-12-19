# Native pricing baseline

Compare [Blasto pricing](../examples/discount.blasto) with [hand-written Rust](reference.rs) on one machine. Use Python 3.9+, Cargo, Rust 1.88+ and a native linker. The runner uses only the Python and Rust standard libraries. Run from the repository root with the regular CLI, which uses the same `rustc` on PATH as the reference.

```sh
cargo build --release --locked
python3 benchmarks/pricing.py
python3 benchmarks/pricing.py --samples 101 --json > target/pricing.json
```

For repeatable comparisons, use the same Rust toolchain, idle hardware and power settings. Record the source revision alongside the JSON. Reports include toolchain and platform details, raw timings, sample counts, executable sizes and measured throughput. A build failure or incorrect answer returns a nonzero exit status.

## What the runner measures

- **Build** measures two complete release builds of each example, including compiler startup and linking. The second pair runs in reverse order. Caches stay warm if already populated. Neither time includes building the Blasto CLI itself.
- **Process** measures launching each compiled example from Python, collecting two lines of output and waiting for exit. The inputs in these programs are constants. LLVM can precompute their answers, so this metric mostly reflects process startup and I/O.
- **Loop** times the two pricing helpers under the [same Rust driver](driver.rs.template). The driver reads runtime values from stdin. It times 10,000 passes over 606 cases with `Instant`, excluding startup, parsing and printing. Reported time covers all 6,060,000 calculations including loop, checksum and `black_box` overhead. JSON throughput uses the median sample.
- **Driver peak** is the highest Linux process high-water mark in KiB from `/proc/self/status` across measured samples. This includes the driver and its data. Unsupported hosts report `null` in JSON. Executable sizes refer to the two ordinary programs.

Each sample uses fresh processes. The runner discards one warm-up pair and alternates execution order. It reports nearest-rank p50 and p95 across 31 measured samples by default. Use more samples before interpreting the tails.

## Verification and limits

For amounts 0, 1, 99, 100, 101 and 4,294,967,295 cents, test every integer discount from 0% through 100%. Check each answer against an independent Python formula, `cents - (cents * pct + 99) // 100`, then check the timed checksum. Both implementations widen the multiplication and check the conversion back to 32 bits.

The source example has no runtime input. For the loop, the script requests `--emit=rust` and adds a temporary wrapper calling the generated private helper `f_due`. Both drivers use the same optimization and overflow flags as the regular CLI. A code generator rename may require updating that wrapper. This is a narrow arithmetic baseline. It cannot establish general speed, model efficiency, HTTP latency or memory use for a larger application.

## Does passing a whole product cost more?

Use a source build after 0.4.0 that supports record parameters. [This benchmark](records.py) checks which budgets can buy one product. One program gives a function the whole product. The other gives it just the price. Both should count 50,000 matching budgets out of 100,000.

```sh
python3 benchmarks/records.py --samples 31
```

Run the same command with `--blasto PATH` to compare another compiler build. Use the same machine and Rust toolchain. Each row compares one name length, 4 or 4,096 bytes. A large gap for the longer name may mean the program is copying text it never reads.

The script checks every answer, skips the warm-up pair and alternates which program runs first. It reports median elapsed time including startup, argument parsing and printing. Build time is excluded. The compiler can simplify the loop, and startup can dominate short runs. This measures a program that reuses one product. Creating many different products may give different results.
