# Compare a PHP function with Blasto

The [PHP reference](discount.php) and [Blasto translation](../discount.blasto) both compute the price after a discount. A person wrote the translation. This example tests the comparison step of a future importer.

**Contract.** Cents range from 0 to 4,294,967,295 and the discount is a whole percentage from 0 to 100. Inputs are already validated. Multiply before dividing, then round the amount due down. For 101 cents at 50% off, the result is 50 cents. Rounding the discount down first would give 51.

PHP uses 64-bit integers for these inputs. Blasto widens both operands to `u64` before multiplication, then uses a checked conversion back to `u32`. A 32-bit intermediate could overflow even when the final result fits.

## Reproduce the check

Use Python 3.11+, Rust 1.88+ with rustup and a linker, Node.js 22+, and Docker. Run from the repository root on Linux or macOS.

```sh
rustup target add wasm32-wasip1
cargo build --release --locked
python3 examples/migration/compare.py --docker-php --blasto target/release/blasto
```

With 64-bit PHP 8 installed you can omit `--docker-php`. The Docker option uses a pinned PHP image and runs it with no network, no writable root filesystem and a read-only copy of the PHP file. The initial image download requires network access.

[compare.py](compare.py) checks all 101 percentages for six amounts, including odd prices and the unsigned 32-bit maximum. It compares PHP, native Blasto and WASI WebAssembly with an independent formula that rounds the discount up and subtracts it. The first mismatch fails the run. The preview has no general input API, so the script compiles a fixture program from the same 606 integer pairs.

This check covers the stated domain at the sampled points. It says nothing about coercion of strings, invalid inputs, exceptions, I/O, framework behavior or the correctness of a converter. Only run the checked-in trusted samples.
