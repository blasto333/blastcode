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

**Source preview.** Use this branch’s compiler for the exported class and shop helpers. With just this checkout, run `node --test tests/contract/measure.test.mjs` to exercise all fifteen supported combinations and invalid plans. The original command above still writes the version 1 report.

In a combined checkout with [Spec #137](https://github.com/blastoinc/blasto/pull/137) at `4b3df1c` or a compatible revision, try this from the root. Node 24 builds and runs the reviewed example locally.

```sh
work=$(mktemp -d)
node spec/check.mjs spec/room.blastospec --plan > "$work/plan.json"
node tests/contract/measure.mjs room blasto-browser < "$work/plan.json" > "$work/report.json"
node spec/check.mjs spec/room.blastospec --results "$work/report.json" --target blasto-browser
```

Expect `{"state":"examples-match","target":"blasto-browser","examples":2}`. The plan gives the runner the counts to try. Only the checker reads the teacher’s answers. If you change the count for `two` in a separate copy of the spec to 3 and keep the original report, the checker rejects the stale input. Run the changed plan and it instead reports a mismatch against the unchanged answer.

| First argument | Operation at revision 1 | Targets |
| --- | --- | --- |
| `room` | `room.seats.v1` | `blasto-native`, `blasto-wasi`, `blasto-worker`, `blasto-browser` |
| `shop` | `shop.price.v1` | Same four |
| `cart` | `cart.total.v1` | Native, WASI and Worker. The migration example has no explicit browser export. |

Select the program and target yourself. The class, shop and cart use version 2 plans. All plans are limited to 64 KiB and 1–64 distinct cases. It checks the input order, exact signatures and route limits against the compiler. The reviewed mappings supply the units and output limits. The compiler cannot infer cents or the size of the room. The report records the actual arguments for each call. A failed build, unsupported pair or invalid plan produces no report. Keep the checker, runner and trusted baseline independent of any proposed change. These results cover the requested cases only.

## Tell a free item from an unknown price

The [catalog](../../examples/catalog/) is a separate version 3 experiment. Check out [Spec #137](https://github.com/blastoinc/blasto/pull/137) at `a6c8c4a` or a compatible revision alongside this source build. Use the same target for the runner and the checker.

```sh
work=$(mktemp -d)
node spec/check.mjs spec/catalog.blastospec --plan > "$work/plan.json"
node tests/contract/measure.mjs catalog blasto-worker < "$work/plan.json" > "$work/report.json"
node spec/check.mjs spec/catalog.blastospec --results "$work/report.json" --target blasto-worker
```

Expect `{"state":"examples-match","target":"blasto-worker","examples":3}`. Repeat with `blasto-native`, `blasto-wasi` or `blasto-browser`. The runner pins `catalog.price.v1` revision 1, item IDs 1 through 3 in `item-id` units and cents from 0 through 4294967295 with `allowMissing: true`. The order and case names come from the plan. The runner never reads saved answers.

On a successful lookup, the runner converts unsigned decimal text such as `"0"` into a number. Only the exact string `"missing"` becomes `{"missing":true}`. A different string, leading zero, invalid input, failed call or unexpected interface stops the whole run without a report. The checker rejects a missing field or null. Swapping free and unknown gives two mismatches. These prices are made up. Keep version 1 and 2 reports integer-only.
