# Blasto development review

**0.3.0 is a source preview.** Work on `main` can move ahead of packaged versions. The website describes the preview separately. Do not publish releases, tags or registry packages during this development pass.

## What you can run

From a source checkout with Rust 1.88+, Cargo and a native linker, build the CLI once.

```sh
cargo build --release --locked
target/release/blasto doc examples/web.blasto --json
target/release/blasto test examples/web.blasto --json
target/release/blasto serve examples/web.blasto
```

Open `http://127.0.0.1:3000/price?cents=101&pct=50` to see `{"cents":50}`. Stop the server with Ctrl+C. Try the [language guide](docs/language/) or give an agent [the short index](https://blasto.dev/llms.txt).

## Decisions to review

| Decision | Why | Evidence and remaining limits |
| --- | --- | --- |
| Write the compiler and server in Rust. | Ship a native executable that handles HTTP without a second runtime. | The local HTTP test verified 606 prices, invalid requests, concurrency and recovery after overflow. Only local GET endpoints with integer parameters are supported. |
| Offer the small CLI and an optional [offline SDK](packaging/sdk/). | A new coding agent can build without installing a package manager or finding a system linker. | The extracted Linux x64 kit compiled native, WASI and HTTP code with an empty PATH. The initial archive was about 166 MiB. The compiler host needs compatible Linux system libraries. |
| Keep function descriptions above declarations. | Agents can read exact signatures, route bounds and source lines in JSON. | [Nine example programs](docs/language/) matched their native and WASI output. The compiler checks signatures. People still need to review descriptions. |
| Verify saved edits before adding live model calls. | A failing test is useful evidence for a repair. A plausible edit alone gives no such assurance. | [Replay](examples/repair/) checked 606 prices on both targets in a network-disabled container. It rejects stale or out-of-scope edits. It has no live model or OS sandbox. |
| Keep preview work out of releases. | Test packages and website changes independently. | npm, Cargo, the Homebrew tap and Docker Hub all have 0.2.1. The npm archive matched the tested bytes. Its workflow timed out after upload. The new check waits longer without retrying the upload. |

## Next work in the plan

- Extend the native language with comparisons, conditional expressions and real program inputs. Verify debug, optimized and WASI behavior.
- Make the first PHP conversion reproducible and clearly reject unsupported PHP. Keep the original PHP reference independent.
- Record a reproducible performance baseline and separate development costs from runtime. No speedup or token-saving claim is established.
- Finish the [phase acceptance tests](PLAN.md#6-build-sequence-and-acceptance-criteria) for model isolation, provider adapters, safe concurrency, packages, multi-architecture deployment and Workers. Keep live operations and security-sensitive approval separate.

[Engineering plan](PLAN.md) · [Language goals](GOALS.md) · [Site build and checks](website/README.md)
