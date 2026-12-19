# Import and compare PHP functions

Try the [addition example](add.php) with **Blasto 0.4.0** or a newer checkout. Use Rust 1.88+, Cargo and a native linker. The development checkout also needs local C/C++ tools to build Tree-sitter and its PHP grammar. Cargo fetches these dependencies on the first build. Start at the repository root.

```sh
cargo build --locked --release
target/release/blasto import php examples/migration/add.php
```

Blasto prints checked source with an empty `main`. The import leaves your file alone and runs neither PHP nor the generated program. No AI service is involved. Follow the [import guide](../../docs/language/migration.md) to call `add(2, 3)` and check that the answer is `5`.

## Count seats with two functions

This example needs the **development checkout after 0.4.0**. Look for `--list` next to `import php` in `target/release/blasto --help`.

In [tickets.php](tickets.php), `seats` adds up guests and staff. The `admission` function checks whether everyone fits. Two guests and one staff member get `Welcome` with three seats and `Waitlist` with two.

```sh
target/release/blasto import php examples/migration/tickets.php --list
target/release/blasto import php examples/migration/tickets.php --function admission
```

The first command lists both functions as candidates. The second checks and prints both because `admission` calls `seats`. Choose `--function seats` for the count alone. To try both outcomes, use the [two tests in the guide](../../docs/language/migration.md#choose-a-function-in-the-development-checkout).

If the list marks a function `blocked`, read the reason beside its name. You can still select a candidate that doesn't call the blocked function. For scripts, put [`--json` last](../../docs/language/migration.md#import-as-json).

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

[cart.py](cart.py) checks the imported function, then compares PHP with a native program, WebAssembly (WASI), a browser build loaded in Node.js and a standalone local HTTP server. Each should report `matched PHP for 5 carts`.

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

To see the repaired calculation work in Chromium, [install Python Playwright and Chromium](../../docs/language/migration.md#check-the-repaired-cart-in-a-browser) and add `--chromium`. Look for `Chromium matched PHP for 5 carts`. Both browser checks use the [same five orders](cart-browser.mjs). They also check that the page gets only `total` and can pass a large whole number without rounding it. The browser loads the compiled calculation directly. No web server or hosting account is needed for that step.

To include the Worker, add `--wrangler /path/to/wrangler` with the path to your Wrangler 4.176.0 executable. The script starts a new local Worker from the repaired file and checks that all five totals match PHP. A server you already started might be running a different build, so `--repair` rejects `--worker`.

### Keep a working cart during edits

[Follow the local walkthrough](../../docs/language/migration.md#keep-the-cart-open-while-you-edit). The [Python preview](cart_dev.py) serves a compiled Blasto CGI program on `127.0.0.1`. Start from a working cart. Save your edit and type `reload`. Type `quit` to stop. Use a regular `.blasto` file up to 1 MiB. The preview refuses symbolic links.

The [Linux test](test-cart-dev.py) holds a build open and checks that the original address still works. It tries invalid edits and a save during compilation. It then loads a valid edit followed by the cart from the offline repair exercise. To run it from the project root with Docker and the development build, use this command.

```sh
python3 examples/migration/test-cart-dev.py target/release/blasto
```

Only use this local example with trusted code. Its five orders and four invalid requests cover the sample's behavior. They cannot prove a change is correct for every order. There is no remote reload command, production rollout or automatic rollback after a successful switch.

## Compare 606 inputs

[compare.py](compare.py) imports the function in [typed.php](typed.php) with `blasto import php --json`. It first checks that the function matches the one in [discount.php](discount.php). The separate file keeps the PHP input and output code outside the importer.

For each of six prices, the script tries all 101 whole percentages from 0 through 100. It compares five sets of results against an independent Python calculation.

- The PHP reference, running on 64-bit PHP 8.
- The imported Blasto function, compiled to native code and WASI WebAssembly.
- The [handwritten Blasto function](../discount.blasto), compiled to both targets.

Use the same tools as the cart check. After building Blasto, run these commands.

```sh
rustup target add wasm32-wasip1
python3 examples/migration/compare.py --docker-php --blasto target/release/blasto
```

Each check should report `passed 606 cases`. The first mismatch stops the run. These cases cover valid whole-cent prices, including zero and the `u32` maximum. They don't test invalid inputs or other PHP behavior.
