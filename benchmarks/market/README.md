# Time a market order

Three bags of apples cost 375 cents. The [market program](../../examples/market/) imports its price calculation from a second file. Build the same program four ways and try all six quantities. A failed build or a wrong answer stops the run.

**Source preview.** The released Blasto 0.5.0 lacks named imports. Use this checkout with Rust 1.88, a native linker, Python 3.9+ and Node 24. On Linux, install a C compiler (`cc`) for the memory probe. Run from the repository root.

```sh
rustup target add wasm32-wasip1
cargo build --release --locked
python3 -I benchmarks/market/run.py > target/market.json
```

The [runner](run.py) works offline with the installed tools. Pass `--blasto PATH` to select another source build. Keep the commit ID alongside the JSON, which includes the compiler digest, host, raw samples and medians. Repeat on the same idle machine when checking a change.

## One local run

Every target returned 125, 250, 375, 500, 625 and 750 cents for one through six bags. This run used Linux 6.18.64 x86-64 on an AMD EPYC 9V74, Rust 1.88.0, Node 24.22.3 and Python 3.12.14. The preview compiler at `85265c7` had a SHA-256 digest that began with `738d78743286`. Other jobs shared the host.

| Entry point | Build (ms) | Fresh process (ms) | Loaded call (ms) | Peak RSS (KiB) | Output (bytes) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Native command | 172.26 | 1.11 | — | 964 | 431056 |
| WASI command in Node | 141.20 | 32.88 | — | 31180 | 71644 |
| Browser API in Node | 198.70 | 34.36 | 0.044 | 31180 | 86835 |
| Worker in Node | 163.53 | 61.78 | 0.206 | 40268 | 84488 |

The host does different work for each entry point. These numbers include that work. They tell us little about multiplication speed, page load time in a browser or request latency on Cloudflare. No network request, deployment or model call runs.

## What each column covers

- **Build** takes the median wall time of four `blasto build --release` calls per target. This includes compiler startup and linking. Building the CLI itself happens separately. The first target rotates. System caches stay in place.
- **Fresh process** times startup through one order, output capture and exit. After one discarded pass, four passes give 24 samples per target. The first target rotates for each quantity. Native runs directly. Node runs the [WASI command](../../tests/wasi.mjs) or [loads a generated adapter](host.mjs) with its WebAssembly module.
- **Loaded call** keeps the adapter and compiled WebAssembly module in memory. After five warm-up passes, each of 20 samples times six calls with answer checks and divides by six. The table shows the median. The browser calls `apples(bags)`. The Worker creates a request for `GET /apples?bags=3` or the matching quantity, invokes `fetch`, checks the status and reads the JSON. Both adapters still create a Wasm instance per order. The commands exit after one order, so they have no loaded samples.
- **Peak RSS** comes from [a separate Linux process](peak.c) running the three-bag order once per target. It reads the child's resident memory high-water mark with `wait4`. This includes process startup and Node where used. Page accounting can vary across runs. Other systems report `null`.
- **Output** counts the uncompressed bytes of the final build. Browser and Worker totals include every emitted file, including scripts and configuration. The host runtime and benchmark code are excluded.
