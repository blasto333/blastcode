# Core syntax v1

If you write a loop that adds three prices today, it should still print the same total after a compiler update. The [v1 examples](v1.json) record that promise for a small part of the language. The version names this set of checks. Some examples need a development checkout after Blasto 0.4.0.

## What stays stable

The six programs cover typed inputs, functions, booleans, strings, arithmetic, namespaces, tests, records, lists, conditions, assignments and loops. Each program must still run unchanged and print its expected output on native and WASI. The six rejected programs must still fail `check` with the expected error category and source line. Error wording can improve.

These cases protect the forms they exercise. They do not prove compiler correctness. Read the [syntax guide](../../docs/language/syntax.md) for details. Passing a list to a function, splitting text into a list and [including the last number in a range](../../docs/language/syntax.md#include-the-last-number) remain previews. The CLI and repair suites check the new range form separately. The [print preview](../../docs/language/syntax.md#print-a-label-and-a-number) keeps single values compatible. The CLI and function suites test several values on one line.

[Local type annotations](../../docs/language/syntax.md#give-a-local-value-a-type) are a separate preview. The CLI tests check integer bounds, text and boolean assignments. The [function checks](../../tests/functions.mjs) compare a saved correction with the reviewed source before running it on native and WASI.

The [JSON size check](../../docs/language/syntax.md#check-the-list-size) is another source preview. Its [decoder checks](../../tests/decode.mjs) run on native, WASI and browser builds. The original `if let` with a plain `else` still works.

## Run the checks

From the repository root, use Rust 1.88 or later, a native linker, Python 3 and Node.js 22 or later.

```sh
rustup target add wasm32-wasip1
cargo build --release --locked
python3 -I tests/syntax.py --blasto target/release/blasto
```

The [runner](../../tests/syntax.py) writes each program to its own temporary directory. It checks the original bytes after each command. Run only reviewed cases because the runner executes the code.

## Change the language

Keep v1 available when adding new syntax. Test a preview separately. For an incompatible change, explain why, show how to update old code and add a new version alongside v1. Keep running the earlier examples and report any unresolved incompatibility. Never change a previous expected result just to make a check pass.
