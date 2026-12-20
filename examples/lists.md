# Look up a menu price

Soup costs $4 and the menu has three prices. Run the [menu example](lists.blasto) from the root of the Blasto 0.5.0 checkout with Rust 1.88 or newer and a native linker.

```sh
cargo build --release --locked
target/release/blasto examples/lists.blasto
```

```output
Soup
4
3
```

The first price is at position zero. In `const prices = [4, 5, 6];`, the expression `prices[0]` reads 4. The last price is `prices[prices.length - 1]`. Lengths and positions use `u32`.

What if a customer asks for an item past the end of the menu? In `item`, the line `if (const name = menu[position])` gives you the name when the item exists. Position 3 takes the `else` branch and returns `"Unavailable"`. A plain `menu[3]` would stop the program with an error, even in a release build.

## Check the first, last and missing items

```sh
target/release/blasto test examples/lists.blasto --release
```

```output
3 passed, 0 failed
```

With Node.js 22+ and Rust's `wasm32-wasip1` target installed, add `--target wasm32-wasip1` to run the same three cases in WebAssembly.

## Limits

- Give each fixed list 1 to 64 items of the same type. Use integers of one width and sign, booleans, strings or [objects with the same interface](products.blasto). You can use expressions such as `[price, price + 1]`.
- Use `const` for a fixed list. To add or remove items, start with a [growable list](groceries.blasto) such as `let menu: string[] = [];`. Both kinds of list stay inside a function. A helper can take a read-only list, as in `function total(prices: u32[]): u32`.
- A program can contain up to 1,024 items across its list literals. Giving an existing list another name shares the same fixed array.
