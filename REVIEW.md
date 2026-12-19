# Blasto development review

**0.3.0 is a source preview.** The published CLI is still 0.2.1. This development pass updates GitHub, the website and temporary test artifacts. It leaves releases and registries alone.

## Try these first

Build once from a checkout with Rust 1.88+, Cargo and a native linker.

```sh
cargo build --release --locked
target/release/blasto run examples/gate.blasto -- Alex 4 3
```

Three guests fit into four seats. The answer is `Alex`. Change `3` to `5` to see `Waitlist`. You can also change the inputs [in the browser](https://blasto.dev/#examples).

To see an AI correction without installing a model, use Node.js 22+ and the WebAssembly target.

```sh
rustup target add wasm32-wasip1
target/release/blasto fix examples/cart.blasto --reply examples/repair/cart-reply.json
```

Three $5 items cost $15. A test catches the $8 mistake. An AI assistant suggested multiplying the price and quantity. Blasto checks its saved answer on both targets. The original stays unchanged.

## Decisions to review

| Decision | Why | What we checked |
| --- | --- | --- |
| Ask a model only when a test fails. | A passing program needs no repair call. | [Fix](docs/language/fix.md) makes one request with the signature, calculation and first failure. [Generation](docs/language/generation.md) fills one missing calculation. Both local server formats passed with synthetic replies. Real model quality remains unmeasured. |
| Make saving a separate choice. | Keep an assistant from silently rewriting a file. | [Tests](tests/fix.mjs) cover preview, failing suggestions, a concurrent edit, an existing backup and a successful `--apply`. Verified fixes get an independent backup, even if an editor can still write to the old file. No deployment is triggered. |
| Generate safe Rust and build HTTP support into the server. | A standalone server can run without a separate language runtime. | [Local HTTP](docs/language/web.md) passed the greeting, 606 prices, invalid queries, concurrent requests and overflow recovery. The [Worker prototype](docs/language/worker.md) passed locally in Node and Wrangler. It has no public endpoint. |
| Import a small PHP function first. | Preserve behavior before tackling a whole application. | [PHP, imported and handwritten code](examples/migration/) agreed on 606 prices across five runs covering PHP and both Blasto targets. The importer rejects unsupported syntax. It cannot convert a PHP application. |
| Offer the small CLI and an optional [Linux x64 SDK](packaging/sdk/). | Agents can start in a clean workspace. | The initial offline kit was about 166 MiB and ran without development tools on PATH. The expanded checks cover guest inputs and PHP import. The SDK requires compatible Linux system libraries. Model and replay commands still use Node.js. |
| Keep examples readable for an intermediate programmer. | Start with a familiar task, show the result and put the reference details last. | [Eleven documented programs](docs/language/) produced the expected native and WASI output. The [agent index](https://blasto.dev/llms.txt) points to short chapters. Tests check the JSON against the compiler. |

## One cart across five runtimes

The [cart](examples/migration/cart.blasto) reuses the exact helper printed by the PHP importer. The [comparison](examples/migration/cart.py) checks five inputs against the original PHP, a native executable, WASI, a standalone HTTP server and local Wrangler. Three $5 items returned $15 everywhere. The empty cart returned zero. The [browser demo](https://blasto.dev/#examples) uses the same source.

The Worker compiler reads the parsed `@GET` declarations and emits one WebAssembly module, a JavaScript adapter, route metadata and a local Wrangler configuration. The adapter validates each request and starts a fresh instance. The compiler generates the route list from the same declarations used by the native server. Tests with the greeting and pricing routes also passed 606 independent prices and malformed request checks. This verifies local behavior only. The experimental service has no public endpoint.

## First speed measurement

One run of the [pricing benchmark](benchmarks/) compared 6,060,000 calculations per sample over 101 samples on a shared AMD EPYC 9V74 Linux x64 host with Rust 1.88.0. The median was **7.36 ms for generated Blasto code** and **7.05 ms for handwritten Rust**. Both used the same Rust compiler, driver and optimization settings. The numbers include the loop and checksum work. They exclude compilation, startup and model calls.

Repeat with `python3 benchmarks/pricing.py --samples 101 --json`. Timing varies with host load. This small arithmetic workload says little about application speed, memory use or model efficiency.

## Before merging

Use the [PR checklist](AGENTS.md#use-a-pull-request-for-every-change) for every change, including website and formula updates. A green build alone does not settle review feedback. Check the latest commit, every conversation and the final review status. Keep release approval separate.

The public repository's [GitHub ruleset](https://github.com/blasto333/blasto/settings/rules/29965230) controls enforcement. An administrator can inspect the proposed settings with `python3 .github/Blasto-GitHub.py` from a checkout using their own GitHub CLI login. After checking the plan, add `--apply` to require resolved conversations and the four CI checks, enable Dependabot alerts and security updates, turn on secret scanning with push protection and configure CodeQL default setup. The script checks each change separately. Review any partial failures in GitHub settings. This is a manual administration tool. CI never receives an admin credential.

## Isolated verification

The optional Linux x64 SDK can run tests and verify a saved fix with `--isolate`. A local Docker container gets a read-only toolchain, a temporary workspace and no external network. Its first job is to verify the kernel limits. A successful handshake permits the CLI to send the selected inputs. The worker has no route to apply changes or call a model. [Setup and limits](docs/language/sdk.md#check-a-fix-in-docker) explain the requirements.

The development machine's Docker engine cannot enforce CPU limits. The command correctly stopped before sending the source. The [SDK workflow](.github/workflows/sdk.yml) exercises the full path on Linux, including native and WASI tests, the saved cart fix and a rejected proposal. These checks do not establish safety for arbitrary hostile programs. Docker, the SDK and the host kernel remain trusted.

## Next work in the plan

- Extend isolated verification to generation and held-out tests. Review how to separate a live model server from the worker before using third-party programs.
- Measure how often local models solve new problems against tests they never see. Compare one-expression repairs with longer rewrites, including all retries and model costs.
- Test a repair of an imported helper across all five runtimes. Add PHP fixtures for unsupported cases and document mismatches.
- Keep the [phase acceptance tests](PLAN.md#6-build-sequence-and-acceptance-criteria) for ownership, collections, safe concurrency, package imports and multi-architecture deployment open.

[Engineering plan](PLAN.md) · [Language goals](GOALS.md) · [Site build and checks](website/README.md)
