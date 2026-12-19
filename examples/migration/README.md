# Import and compare PHP functions

Try the [addition example](add.php) with the **0.3.0 source preview**. From the repository root, use Rust 1.88+, Cargo and a native linker.

```sh
cargo build --release --locked
target/release/blasto import php examples/migration/add.php
```

The importer reads a single typed integer function as text. It prints checked Blasto source with an empty `main`. It runs neither PHP nor the generated program. Follow the [import guide](../../docs/language/migration.md) to call `add(2, 3)` and check that the answer is `5`.

## Compare 606 inputs

[compare.py](compare.py) imports the function in [typed.php](typed.php) with `blasto import php --json`. It first checks that the function matches the one in [discount.php](discount.php). The separate file keeps the PHP input and output code outside the importer.

For each of six prices, the script tries all 101 whole percentages from 0 through 100. It compares five sets of results against an independent Python calculation.

- The PHP reference, running on 64-bit PHP 8.
- The imported Blasto function, compiled to native code and WASI WebAssembly.
- The [handwritten Blasto function](../discount.blasto), compiled to both targets.

Use Python 3.11+, Node.js 22+ and Docker on Linux or macOS. After building the preview, run these commands.

```sh
rustup target add wasm32-wasip1
python3 examples/migration/compare.py --docker-php --blasto target/release/blasto
```

The Docker option downloads a pinned PHP image if needed. It runs PHP with networking disabled and a read-only filesystem. If you have 64-bit PHP 8 installed, omit `--docker-php`.

Each check should report `passed 606 cases`. The first mismatch stops the run. These cases cover valid whole-cent prices, including zero and the `u32` maximum. They don't test invalid inputs or other PHP behavior.
