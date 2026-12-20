# Check a shop discount across three targets

A $5 order costs $4 after 20% off. An empty order still costs $0. The [Blasto program](shop.blasto) uses cents and whole percentages.

From the repository root, use Rust 1.88 with the WASI target and Node 24.

```sh
rustup target add wasm32-wasip1
cargo build --release --locked
node tests/contract/check.mjs
```

Success prints a single line for the Spec and AI workstreams.

```json
{"version":1,"operation":"shop.price.v1","revision":1,"results":[{"id":"discount","actual":400},{"id":"empty","actual":0}]}
```

The check runs the native executable, WASI and the compiled GET Worker locally. It compares actual results and checks that the compiler and Worker describe the same route. The Worker runs under Node without a Cloudflare account. The test uses this reviewed program only and makes no requests to an AI model.

Why check the route too? Lowering the maximum discount from 100% to 99% leaves both 20% examples unchanged. The check builds a temporary copy with that change, confirms that it loses the 100% discount and verifies that the original route contract catches the change. A failed check exits with an error before printing results.
