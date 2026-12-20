# Import PHP functions

Add two numbers in PHP, then run the same calculation in Blasto. Start with [examples/migration/add.php](https://github.com/blasto333/blasto/blob/main/examples/migration/add.php).

```php
<?php
function add(int $a, int $b): int
{
    return $a + $b;
}
```

## Import from a checkout

The [experimental branch](https://github.com/blasto333/blasto/tree/experiment/blasto-agreement/experiments/agreements/migrate) also has separate tools to scan a local PHP folder and test a calculation against examples from an existing app. The following commands cover the released CLI.

Blasto 0.5.0 can import a named function with `int` inputs, an `int` result and a single `return`. The importer reads the file, checks the generated Blasto and prints it. It runs neither program, leaves your files alone and needs no PHP installation or AI model.

To build the compiler, use Rust 1.88+, Cargo, a native linker and C/C++ build tools. The first build downloads Tree-sitter and its PHP grammar. Run these commands from the repository root.

```sh
cargo build --locked --release
target/release/blasto import php examples/migration/add.php
```

Copy the result into a new `add.blasto` file. Blasto maps PHP `int` to `i64` and leaves `main` empty.

## Verify the translation

Add a test and make `main` print the answer. The complete file should look like this.

```blasto
function add(a: i64, b: i64): i64 {
    return a + b;
}

test(add(2, 3) === 5);

function main(): void {
    console.log(add(2, 3));
}
```

```output
5
```

```sh
target/release/blasto test add.blasto
target/release/blasto run add.blasto
```

## Choose a function in the development checkout

Use `--list` to see which functions Blasto can import from a PHP file. Tree-sitter reads the file without running it.

In [tickets.php](https://github.com/blasto333/blasto/blob/main/examples/migration/tickets.php), two guests and one staff member need three seats. First, find the functions in the file.

```sh
target/release/blasto import php examples/migration/tickets.php --list
```

```output
4  seats  candidate
9  admission  candidate
```

The numbers are PHP line numbers. A `candidate` looks supported. Listing skips compilation. A `blocked` entry explains what stopped the translation.

```sh
target/release/blasto import php examples/migration/tickets.php --function admission
```

This imports `admission` and the `seats` function it calls. Choose `--function seats` to get just the counter. Omit both options to import every function.

Blasto checks the whole file for syntax errors. Selecting a function lets you skip unrelated blocked functions. If a helper you need is blocked, fix it first.

Copy the result into a new `tickets.blasto` file. Add two tests and replace the empty `main` to try both outcomes.

```blasto
function seats(guests: i64, staff: i64): i64 {
    return guests + staff;
}

function admission(guests: i64, staff: i64, available: i64): string {
    const needed = seats(guests, staff);
    if ((needed <= available)) {
        return "Welcome";
    } else {
        return "Waitlist";
    }
}

test(admission(2, 1, 3) === "Welcome");
test(admission(2, 1, 2) === "Waitlist");

function main(): void {
    console.log(admission(2, 1, 3));
    console.log(admission(2, 1, 2));
}
```

```output
Welcome
Waitlist
```

```sh
target/release/blasto test tickets.blasto
target/release/blasto run tickets.blasto
```

## Use an imported function on the web

The [shopping cart](https://github.com/blasto333/blasto/tree/main/examples/migration) imports a PHP calculation and calls it from a Blasto web route. [Try the same file on your computer and in a local Worker](https://blasto.dev/docs/worker.md).

## Check a fix after importing

The [cart check](https://github.com/blasto333/blasto/tree/main/examples/migration#repair-an-imported-cart) breaks a temporary copy so three $5 items cost $8. It tries two saved fixes without calling a model. An extra cart catches a guess that every item costs $5.

Use the source build with Python 3.11+, Node.js 22.19+, the WASI target and Docker.

```sh
python3 examples/migration/cart.py --docker-php --blasto target/release/blasto --repair
```

Look for `matched PHP for 5 carts`. Three $5 items now cost $15. An empty cart costs $0. The check runs the repaired code on your computer, in WebAssembly with WASI, in a browser module loaded by Node.js and on a local HTTP server. GitHub Actions also tests a local Cloudflare Worker.

### Check the repaired cart in a browser

For a real browser run, install Python Playwright and Chromium in your development environment. Add `--chromium` to the same command.

```sh
python3 -m pip install playwright
python3 -m playwright install chromium
python3 examples/migration/cart.py --docker-php --blasto target/release/blasto --repair --chromium
```

Look for `Chromium matched PHP for 5 carts`. The page loads the repaired `total` function and calls it locally. Only the calculation goes into the browser build. The checkout route, tests and saved replies stay on your computer. This is a local test. It leaves your project files and live site alone.

## Keep the cart open while you edit

Three $5 items cost $15. Break the formula in a copy and the page still shows $15. Only a change that passes the checks takes over.

Use a trusted local copy of this example on Linux or macOS. You need Python 3.11+, Docker, Node.js 22.19+, Rust and the WASI target. From the project folder, start the preview in one terminal.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
work=$(mktemp -d)
cp examples/migration/cart.blasto "$work/cart.blasto"
echo "$work/cart.blasto"
python3 examples/migration/cart_dev.py --blasto target/release/blasto --docker-php "$work/cart.blasto"
```

Open `http://127.0.0.1:3000/cart?price=5&quantity=3` in your browser. Look for `{"total": 15}`.

1. Open the file whose path the command printed. Replace `price * quantity` with `price + quantity`. Save the file.
2. Type `reload` in the terminal and press Enter. The test catches $8. Look for `Kept previous cart.` Refresh the page. It still shows $15.
3. Change the formula to `quantity * price`, save and type `reload` again. This time you see `Loaded new cart.`
4. Type `quit` to stop. The file you edited stays where you saved it.

The [preview](https://github.com/blasto333/blasto/blob/main/examples/migration/cart_dev.py) runs the tests on native and WASI builds. It checks five orders against PHP and rejects four invalid requests before switching. If you edit the file again during the build, type `reload` once more to check the latest version.

Python keeps the local address open. A compiled Blasto [CGI program](https://blasto.dev/docs/web.md) answers each cart request. This example accepts only the sample cart route. It runs on your computer without calling AI, changing the source file or publishing anything.

## Import as JSON

```sh
target/release/blasto import php examples/migration/add.php --json
```

```json
{
  "ok": true,
  "schema": "blasto.import.v1",
  "language": "php",
  "source": "function add(a: i64, b: i64): i64 {\n    return a + b;\n}\n\nfunction main(): void {}\n"
}
```

For scripts and agents, put `--json` last. Require exit status 0 and `ok: true`.

- Imports use `blasto.import.v1`, including `--function admission --json`. Save only the decoded `source` string to a new file.
- `--list --json` returns `blasto.import.list.v1`, `language: "php"` and a `functions` array. Each entry has `name`, one-based `line`, `status` and `reason`. The reason is null for a `candidate`. A successful list can include `blocked` entries.
- Errors exit nonzero and include `ok: false`, `code`, `file`, `line`, `column` and `message`. For `import` errors, look in the message for the PHP line. The separate line and column can be null. For `usage`, choose either `--list` or `--function name`. For `toolchain`, run `blasto doctor`.

## Supported input

Start with a UTF-8 `.php` file containing only named functions. Use ASCII names valid in both languages. The opening `<?php` tag followed by whitespace and `declare(strict_types=1);` are optional. Omit the closing tag and keep input and output in a separate file.

Blasto accepts parameters, decimal integers without leading zeros, parentheses, `+`, `-`, `*` and two-argument `intdiv`. Use lowercase keywords and `//` comments. PHP's `5 / 2` gives `2.5`, so the importer rejects `/`. Use `intdiv` only for whole-number division.

Blasto also accepts these features.

- Use explicit `int`, `bool` and `string` types. They become `i64`, `boolean` and `string`. Keep quoted text free of escapes and embedded variables.
- Assign local values before the first `if`. Use `.` between strings to join them. Integer remainder uses `%`. Reassignments must keep the same type. Use boolean conditions, braces around nested branches and a return value on every path. Supported forms include `if`, `elseif`, `else`, early returns and full ternary expressions.
- Compare integers with `<`, `<=`, `>` or `>=`. Use `===` or `!==` for same-type equality checks. Combine booleans with `!`, `&&` and `||`.
- Call helpers in the same file by their exact names. Pass arguments in order. Recursion, loops, classes and dynamic calls are blocked.
- With one integer, boolean, string or short list literal, `json_encode` maps to `JSON.stringify`. A list needs 1 to 64 values of the same type and no explicit keys. The PHP function `strlen` becomes `.bytes()` and counts UTF-8 bytes. See the [built-in functions](https://blasto.dev/docs/syntax.md). JSON flags, extra arguments, floats, general PHP arrays and objects are unsupported. Avoid the minimum signed integer with `abs` or with `% -1`.
- `str_replace("Tea", "Milk", $order)` becomes `order.replaceAll("Tea", "Milk")`. Use three strings. An empty search leaves the text unchanged. Arrays and the optional replacement count are unsupported. If the importer asks for local variables, save the three arguments in their original order before calling `str_replace`. This preserves the order of calculations that could fail.
- `str_repeat("Hi", 2)` becomes `"Hi".repeat(2)`. Use a string and a nonnegative integer. Both replacements and repeats must fit in 1 MiB of UTF-8 text.
- Keep files within 256 KiB and 128 functions, with up to 32 parameters per function. Split long or deeply nested calculations into smaller helpers.

Compare results against 64-bit PHP before switching callers. Keep every intermediate value within `i64`. PHP can switch to floating point on overflow. Blasto checks overflow. Keep generated text within the 1 MiB limit per join, replacement, repeat or JSON call. Avoid division by zero and dividing the minimum signed integer by `-1`. The [comparison guide](https://github.com/blasto333/blasto/tree/main/examples/migration) shows how to test a larger function.
