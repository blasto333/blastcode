# Look up a menu price

Soup costs $4 and the menu has three prices. Run the [menu example](lists.blasto) from a checkout with the fixed-list preview. It needs Rust 1.88 or newer and a native linker.

```sh
cargo build --release --locked
target/release/blasto examples/lists.blasto
```

```output
Soup
4
3
```

The first price is at position zero. In `let prices = [4, 5, 6];`, the expression `prices[0]` reads 4. The last price is `prices[len(prices) - 1]`. Lengths and positions use `u32`.

Check `position < len(menu)` before reading an unfamiliar position. The `item` function returns `"Unavailable"` for position 3. A lookup past the end stops the program with an error, including in a release build.

## Check the first, last and missing items

```sh
target/release/blasto test examples/lists.blasto --release
```

```output
3 passed, 0 failed
```

With Node.js 22+ and Rust's `wasm32-wasip1` target installed, add `--target wasm32-wasip1` to run the same three cases in WebAssembly.

## Limits

- Give each list 1 to 64 items of the same type. Use integers of one width and sign, booleans, strings or [records of one type](products.blasto) in the latest source. You can use expressions such as `[price, price + 1]`.
- Lists stay local. Bind a list with `let`. Mutable bindings are for individual numbers, strings and booleans. Read one item at a time. The compiler rejects nested lists, item assignments and list parameters or return types. A helper named `len` takes precedence over the built-in function.
- A program can contain up to 1,024 items across its list literals. Giving an existing list another name shares the same fixed array.
