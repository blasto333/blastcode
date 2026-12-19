# Import a typed PHP function

Add two numbers in PHP, then run the same calculation in Blasto. Start with [examples/migration/add.php](https://github.com/blasto333/blasto/blob/main/examples/migration/add.php).

```php
<?php
function add(int $a, int $b): int
{
    return $a + $b;
}
```

## How the rules work

The [PHP reader](https://github.com/blasto333/blasto/blob/v0.4.0/src/import_php.rs) recognizes a function and translates each supported part. For example, `$price * $quantity` becomes `price * quantity`. Three items at $5 still cost $15. Blasto checks the new code before printing it. You still need tests to check what the code does.

A PHP calculation like `5 / 2` can give `2.5`. The importer stops there because this version of Blasto only has whole numbers. Use `intdiv` only when the original rule really does call for whole-number division.

## Import from a checkout

**Blasto 0.4.0** reads the PHP file as text and checks the generated Blasto without running either program. You don't need PHP or a model to import a function.

From the repository root with Rust 1.88+, Cargo and a native linker installed, run these commands.

```sh
cargo build --release --locked
target/release/blasto import php examples/migration/add.php
```

The command prints a complete Blasto file. Copy it into a new `add.blasto` file. The importer maps PHP `int` to Blasto `i64` and leaves `main` empty.

## Verify the translation

Add a test and make `main` print the answer. The complete file should look like this.

```blasto
fn add(a: i64, b: i64) -> i64 !pure {
    a + b
}

test add(2, 3) == 5

fn main() {
    print(add(2, 3))
}
```

```output
5
```

```sh
target/release/blasto test add.blasto
target/release/blasto run add.blasto
```

The first command checks the expected sum. The second prints `5`.

## Use an imported function on the web

The [shopping cart](https://github.com/blasto333/blasto/tree/main/examples/migration) starts with a PHP function that multiplies a price by a quantity. A Blasto function handles the web request and calls the imported calculation. [Try the same file on your computer and in a local Worker](https://blasto.dev/docs/worker.md).

## Check a fix after importing

What happens if someone edits the new calculation and three $5 items suddenly cost $8? The [cart check](https://github.com/blasto333/blasto/tree/main/examples/migration#repair-an-imported-cart) makes that mistake in a temporary copy. It tries two saved answers without calling a model. An extra cart catches a guess that every item costs $5. Multiplication passes.

Use the source build with Python 3.11+, Node.js 22.19+, the WASI target and Docker. From the project root, run the following command.

```sh
python3 examples/migration/cart.py --docker-php --blasto target/release/blasto --repair
```

Look for `matched PHP for 5 carts` for native, WASI and the local HTTP server. CI also builds and tests a local Cloudflare Worker from the repaired copy.

## Import as JSON

```sh
target/release/blasto import php examples/migration/add.php --json
```

```json
{
  "ok": true,
  "schema": "blasto.import.v1",
  "language": "php",
  "source": "fn add(a: i64, b: i64) -> i64 !pure {\n    a + b\n}\n\nfn main() {}\n"
}
```

Require exit status 0 and `ok: true`. Save only the decoded `source` string to a new file. A failed import exits nonzero and returns `ok: false`, `code` and `message`. For `import` errors, read the one-based PHP line in the message. For `toolchain` errors, run `blasto doctor`.

## Supported input

- Use one named function with `int` parameters, an `int` result and a single `return` statement. Use ASCII names valid in both languages.
- The opening `<?php` tag followed by whitespace and `declare(strict_types=1);` are optional. Use lowercase keywords and `//` comments. Omit the closing tag.
- Use parameter variables, decimal integers without leading zeros, parentheses, `+`, `-`, `*` or two-argument `intdiv`. The importer rejects `/`, assignments, other calls, branching, arrays and input or output.

Compare results against 64-bit PHP before switching callers. Keep every intermediate value within `i64`. PHP can switch to floating point on overflow. Blasto checks overflow. Avoid division by zero and dividing the minimum signed integer by `-1`. The [comparison guide](https://github.com/blasto333/blasto/tree/main/examples/migration) shows how to test a larger function.
