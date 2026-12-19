# Loop reading programs

[read-train.json](read-train.json) contains 48 programs with three inputs each.
Each case pairs a list of command-line arguments with the expected printed lines.
The answer omits the last newline. Keep spaces and internal newlines as written.

| ID prefix | Programs | Examples |
| --- | ---: | --- |
| `trace_loops_count_` | 12 | Count votes, track a streak, wrap a clock |
| `trace_loops_iter_` | 12 | Trace empty ranges, nested loops and reverse order |
| `trace_loops_total_` | 12 | Add prices, multiply choices and join path names |
| `trace_loops_exit_` | 12 | Stop a search, skip blank labels and leave an inner loop |

## Verify all 144 cases

Use the source checkout with Rust 1.88+, a native linker, Python 3.9+ and Node.js 22+.
Review any changes to the programs before running them. From the repository root, run

```sh
rustup target add wasm32-wasip1
cargo build --release --locked
python3 -I benchmarks/open-model/training-v2/loops/verify.py
```

The verifier reads only this training file. It checks the format, unique IDs and
sources, and distinct inputs within each program. It runs `blasto check`, builds
each program for both targets and compares stdout byte for byte, including the
last newline. Any stderr or nonzero exit from a program fails the check.

All 144 cases passed on native Linux and again on WASI. No model was trained.
The [pilot trainer](../../train.py) pins its own data and reads only the first
case per program. A future training run should use each case here as a separate
prompt and answer.
