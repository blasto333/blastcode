# Share a market price calculation

Three bags of apples cost 375 cents. Each bag costs 125 cents. The market sells one to six bags per order.

**Source preview.** Build this branch with Rust 1.88. The released 0.5.0 compiler lacks named imports and exports. From the repository root, try three bags.

```sh
cargo build --release --locked
target/release/blasto run examples/market/main.blasto -- 3
```

Expect `375`. Try `7` and the command asks you to choose 1 to 6 bags.

## How the files work together

[The market program](main.blasto) starts with `import { Order, subtotal } from "./prices.blasto";`. The path starts with `./` because [the price helpers](prices.blasto) live beside the program.

- `Order` names the price in cents and the quantity.
- `subtotal` multiplies them. It converts both numbers to `u32` first so the result fits.
- `apples` sets the price, fills in the number of bags and calls `subtotal`.

Run the file with `main`. Blasto reads the named exports from the local file. You can reuse the same calculation for another product by giving it a different order.

## Add up saved orders

Three bags at 125 cents each and two at 50 cents each cost **475 cents**. [A second program](orders.blasto) imports the same `Order` and `subtotal`. It reads one JSON object per line from standard input. In a shell with `printf`, try this from the repository root.

```sh
printf '%s\n' '{"unitCents":125,"quantity":3}' '{"unitCents":50,"quantity":2}' | target/release/blasto run examples/market/orders.blasto
```

Expect `475`. This example uses saved prices and quantities. Each must be a whole number from 0 to 65,535. The apple stand’s one-to-six limit applies to the separate `/apples` route and its command.

The program skips blank lines. Empty input totals zero. A missing, repeated or invalid field stops the command without printing a partial total. It uses a wider integer for the sum. Input must fit in 1 MiB and split into at most 1,024 parts, including blank lines and the empty part after a final newline. Use only trusted sample data.

## Check all four builds

With Node 24 and the WASI target, run these local checks.

```sh
rustup target add wasm32-wasip1
target/release/blasto test examples/market/main.blasto
node examples/market/check.mjs
```

Expect three Blasto tests to pass. [The runner](check.mjs) checks all six quantities in native and WASI commands, a local Worker and the browser WebAssembly module. For three bags the Worker answers `GET /apples?bags=3` with `{"cents":375}` and the browser call `apples(3)` gives `375`.

The browser exposes only `apples`. It uses `subtotal` internally. The runner checks that the unused `pickup` helper’s message stays out of both browser files. No deployment or AI service is involved.
