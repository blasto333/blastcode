# Look up the latest price

Item 2 used to cost 200 cents. Now it is free. Item 3 has no price yet. The shop needs to tell those apart.

**Source preview.** Build from this branch using Rust 1.88. The released 0.5.0 compiler lacks `findLast` and `export`. From the repository root, try item 2.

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

The terminal rejects numbers outside 1 through 3. The Worker and browser check the upper limit of 3 before calling `lookup`. Zero is a valid unsigned number, so the helper checks it separately. The browser returns `"invalid"` and the Worker returns HTTP 200 with `{"price":"invalid"}`. A missing or duplicate query parameter gives HTTP 400.
