# Import and compare PHP functions

Try the [addition example](add.php) with the **0.3.0 source preview**. From the repository root, use Rust 1.88+, Cargo and a native linker.

```sh
cargo build --release --locked
target/release/blasto import php examples/migration/add.php
```

The importer reads a single typed integer function as text. It prints checked Blasto source with an empty `main`. It runs neither PHP nor the generated program. Follow the [import guide](../../docs/language/migration.md) to call `add(2, 3)` and check that the answer is `5`.

## Try a shopping cart

Three items at 5 each cost 15. Import [cart.php](cart.php) and compare the generated `total` function with the first function in [cart.blasto](cart.blasto). They match exactly.

```sh
target/release/blasto import php examples/migration/cart.php
target/release/blasto run examples/migration/cart.blasto -- 5 3
```

The second command prints `15`. We replaced the empty `main` with a call to `checkout`. It accepts a price and quantity as nonnegative whole numbers, then calls `total`. The same `checkout` function handles web requests to `/cart`.

### Check five carts

Use Python 3.11+, Node.js 22.19+ and Docker on Linux or macOS. The first run can download a pinned PHP image and the server libraries. PHP runs with networking disabled and a read-only filesystem. If you have 64-bit PHP 8 installed, omit `--docker-php`.

```sh
rustup target add wasm32-wasip1
python3 examples/migration/cart.py --docker-php --blasto target/release/blasto
```

[cart.py](cart.py) checks the imported function, then compares PHP with a native program, WebAssembly (WASI) and a standalone local HTTP server. Each should report `matched PHP for 5 carts`.

### Include a local Cloudflare Worker

Build the same file into a new folder and start Wrangler. This runs on your computer without deploying anything.

```sh
target/release/blasto build examples/migration/cart.blasto --emit=worker -o target/cart-worker
npx --yes wrangler@4.176.0 dev --local --config target/cart-worker/wrangler.jsonc
```

Open `http://127.0.0.1:8844/cart?price=5&quantity=3`. You should see `{"total":15}`. In another terminal, run the same checks with the Worker included.

```sh
python3 examples/migration/cart.py --docker-php --blasto target/release/blasto --worker http://127.0.0.1:8844
```

Look for `Worker matched PHP for 5 carts`. Press Ctrl+C in the first terminal to stop Wrangler.

### Repair an imported cart

The test breaks the imported calculation in a temporary file. Three $5 items cost $8. An extra cart with $4 items catches an answer that only works when the price is $5. Blasto verifies the correct answer and keeps the broken copy as a backup. Both answers are synthetic. No AI service is involved.

```sh
python3 examples/migration/cart.py --docker-php --blasto target/release/blasto --repair
```

To include the Worker, add `--wrangler /path/to/wrangler` with the path to your Wrangler 4.176.0 executable. The script starts a new local Worker from the repaired file and checks that all five totals match PHP. A server you already started might be running a different build, so `--repair` rejects `--worker`.

## Compare 606 inputs

[compare.py](compare.py) imports the function in [typed.php](typed.php) with `blasto import php --json`. It first checks that the function matches the one in [discount.php](discount.php). The separate file keeps the PHP input and output code outside the importer.

For each of six prices, the script tries all 101 whole percentages from 0 through 100. It compares five sets of results against an independent Python calculation.

- The PHP reference, running on 64-bit PHP 8.
- The imported Blasto function, compiled to native code and WASI WebAssembly.
- The [handwritten Blasto function](../discount.blasto), compiled to both targets.

Use the same tools as the cart check. After building the preview, run these commands.

```sh
rustup target add wasm32-wasip1
python3 examples/migration/compare.py --docker-php --blasto target/release/blasto
```

Each check should report `passed 606 cases`. The first mismatch stops the run. These cases cover valid whole-cent prices, including zero and the `u32` maximum. They don't test invalid inputs or other PHP behavior.
