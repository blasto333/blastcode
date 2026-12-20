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

## Measure the inputs as well as the answer

**Source preview.** Use this branch’s compiler for the exported class and shop helpers. With just this checkout, run `node --test tests/contract/measure.test.mjs` to exercise all eleven supported combinations and invalid plans. The original command above still writes the version 1 report.

In a combined checkout with [Spec #137](https://github.com/blasto333/blasto/pull/137) at `4b3df1c` or a compatible revision, try this from the root. Node 24 builds and runs the reviewed example locally.

```sh
work=$(mktemp -d)
node spec/check.mjs spec/room.json --plan > "$work/plan.json"
node tests/contract/measure.mjs room blasto-browser < "$work/plan.json" > "$work/report.json"
node spec/check.mjs spec/room.json --results "$work/report.json" --target blasto-browser
```

Expect `{"state":"examples-match","target":"blasto-browser","examples":2}`. The plan gives the runner the counts to try. Only the checker reads the teacher’s answers. If you change the count for `two` in a separate copy of the spec to 3 and keep the original report, the checker rejects the stale input. Run the changed plan and it instead reports a mismatch against the unchanged answer.

| First argument | Operation at revision 1 | Targets |
| --- | --- | --- |
| `room` | `room.seats.v1` | `blasto-native`, `blasto-wasi`, `blasto-worker`, `blasto-browser` |
| `shop` | `shop.price.v1` | Same four |
| `cart` | `cart.total.v1` | Native, WASI and Worker. The migration example has no explicit browser export. |

Select the program and target yourself. The runner accepts a version 2 plan up to 64 KiB with 1–64 distinct cases. It checks the input order, exact signatures and route limits against the compiler. The reviewed mappings supply the units and output limits. The compiler cannot infer cents or the size of the room. The report records the actual arguments for each call. A failed build, unsupported pair or invalid plan produces no report. Keep the checker, runner and trusted baseline independent of any proposed change. These results cover the requested cases only.
