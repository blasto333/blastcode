# Native pricing baseline

To measure a complete command and its WebAssembly builds, try the [market example](market/). It checks every answer and reports build time, process startup through exit, repeated calls, memory and file sizes.

For AI-generated programs see the [small-model comparison](open-model/).

Compare [Blasto pricing](../examples/discount.blasto) with [hand-written Rust](reference.rs) on one machine. Use Python 3.9+, Cargo, Rust 1.88+ and a native linker. The runner uses only the Python and Rust standard libraries. Run from the repository root with the regular CLI, which uses the same `rustc` on PATH as the reference.

```sh
cargo build --release --locked
python3 benchmarks/pricing.py
python3 benchmarks/pricing.py --samples 101 --json > target/pricing.json
```

For repeatable comparisons, use the same Rust toolchain, idle hardware and power settings. Record the source revision alongside the JSON. Reports include toolchain and platform details, raw timings, sample counts, executable sizes and measured throughput. A build failure or incorrect answer returns a nonzero exit status.

## Look up a function in a project

In a development build after 0.4.0, run `python3 benchmarks/project-map.py --files 100 --samples 9` from the repository root. It creates temporary files, finds one helper and checks that an unchanged lookup and an edit in another file produce the same result. Each sample uses a fresh home and project. The median includes CLI startup and output capture. Only the [Blasto map](../docs/language/documentation.md#find-a-function-in-a-project) starts empty. The operating system can reuse file contents. This measures local lookup time. No AI model runs.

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

## Check 50 repairs offline

Three $7 mugs cost $21. A function that always returns `21` gets the first order right. Give it two $4 mugs and it still says $21. The correct formula, `price * count`, gives $8.

The latest checkout after 0.4.0 includes [ten tasks](repair_cases.py). Each has five mistakes, one visible test and three more tests that stay out of the request. The [runner](repairs.py) compares a constant answer with the correct formula. It uses the real compiler and saved replies. It never calls a model or applies a change.

Use Python 3.9+, Node.js 22+ and the [source build](../README.md#install-from-source) with `rustup target add wasm32-wasip1`. Run from the repository root.

```sh
python3 benchmarks/repairs.py --quick
python3 benchmarks/repairs.py > target/repairs.json
```

- The first command tries five bugs, one per category. The full run should report 50 `hidden_regression` and 50 `verified` outcomes. Each original failure must reproduce on native and WASI. An unexpected decision stops the run.
- Each case starts in its own temporary folder. `replay` reproduces the failure. `fix --reply --hidden-tests` checks each proposed formula. Changing the original source during verification fails the run.
- The JSON report identifies the suite and compiler by their SHA-256 digests. It includes a category for each scored case, the outcome of each attempt and elapsed milliseconds for reproducing or checking the change. Times include compilation and running the tests. They exclude generating suggestions. Use the same host and record the source revision, Rust and Node versions when comparing runs.

### Score saved suggestions

Use a **new** folder for the public inputs. Keep the report outside the folder. Each case gets a folder with a short ID containing only `program.blasto` and `request.json`.

```sh
python3 benchmarks/repairs.py --quick --export target/questions > target/requests.json
```

Give a reviewer only one case at a time. The [local suggestion guide](../docs/language/repair.md#ask-for-a-suggestion-between-two-checks) explains the separate model step. Never give the reviewer the answer file, other tasks, benchmark code or repository access. The additional tests are public in this repository.

For each case, put a saved [reply](../docs/language/repair.md#exchange-a-fix-with-an-agent) in a separate `target/answers` folder. Use the case folder's ID as the file name followed by `.json`. Keep the exact `id` and `rev` from the request inside the reply. Check only trusted replies on your machine. This script runs the host compiler without a sandbox.

```sh
python3 benchmarks/repairs.py --quick --replies target/answers > target/scores.json
```

Use the same selection for export and scoring. Omit `--quick` from both commands for all 50 cases. The report counts every case. Missing files, invalid replies, old revisions and failed tests all prevent a successful exit. It omits reply text and extra test values.

The built-in controls test the checker. Ten tasks with five variations each are a small, related sample. A real model comparison needs clear requirements, independent sessions, a common retry budget and records of token use and costs. A single example can fit many formulas.
