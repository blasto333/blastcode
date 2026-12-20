# Look up the latest price

Item 2 used to cost 200 cents. Now it is free. Item 3 has no price yet. The shop needs to tell those apart.

**Source preview.** Build from this branch using Rust 1.88. The released 0.5.0 compiler lacks `findLast`, `export` and two-sided route limits. From the repository root, try item 2.

```sh
cargo build --release --locked
target/release/blasto run examples/catalog/price.blasto -- 2
```

Expect `0`. Try the other item numbers too.

| Item | Terminal | Worker response |
| --- | --- | --- |
| 1 | `500` | `{"price":"500"}` |
| 2 | `0` | `{"price":"0"}` |
| 3 | `missing` | `{"price":"missing"}` |

[The program](price.blasto) lists each price change, oldest first. `prices.findLast(row => row.item === item)` starts at the end and stops at the first match. The `if` branch reads the price in cents, even when it is zero. The `else` branch handles an item with no match. The helper returns text so a caller can tell `"0"` from `"missing"`.

## Check all four builds

With Node 24 and the WASI target, run the checks locally.

```sh
rustup target add wasm32-wasip1
node examples/catalog/check.mjs
```

[The check](check.mjs) runs the five tests in the source and calls the same `lookup` function in native and WASI commands, a local Worker and the browser WebAssembly module. For example, `GET /price?item=2` and `lookup(2)` both give the latest price. The prices are made up. No deployment or AI service is involved.

The route allows item numbers 1 through 3. Try 0 or 4 and the Worker returns HTTP 400 while the browser throws a `RangeError`. The check also calls both WebAssembly modules directly to verify the limits still apply without their JavaScript adapters.

An ordinary Blasto call skips the route. That’s why `lookup` also checks the item number itself. For 0 or 4 it returns `"invalid"`, and the terminal command fails with a message.
