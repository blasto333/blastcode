# JSON value comparison

The TypeScript-style compiler gave matching native and WASI results. All 30 encoding
checks matched Rust. Of 517 typed list checks per target, 512 agreed with
`serde_json` 1.0.157. Two inputs explain the five differences.

| JSON input | List item type | Blasto | Rust |
| --- | --- | --- | --- |
| `[-0]` | `i8`, `i16`, `i32`, `i64` | Returns `[0]` | Rejects negative zero as a floating-point value when reading integers |
| `[["Tea",2,false]]` | `Item` | Rejects the inner array because an interface requires an object | Serde's derived struct decoder also accepts fields in order, giving `[{"name":"Tea","count":2,"bought":false}]` |

## Run both targets

Use this checkout with Rust 1.88+, a native linker and Node.js 22+. Run from
the repository root.

```sh
rustup target add wasm32-wasip1
cargo test --locked --test json_parity -- --include-ignored --show-output
```

The default `cargo test` runs the native test. The command above also runs WASI
with [the Node runner](../../tests/wasi.mjs) and prints each difference.
The test fails if a difference appears, changes or disappears.

## What the test compares

The [Rust test](../../tests/json_parity.rs) builds [one Blasto program](parity.blasto)
per target. It parses each encoded result as a JSON value. That lets Blasto
escape slashes and write accents as Unicode escapes without changing the
answer. The cases include empty text, combining accents, emoji, control
characters, objects, and fixed and growable arrays.

For each of 47 inputs, Rust reads the original text directly into a typed
`Vec<T>` for each of 11 item types. The interface requires all three fields and
rejects extra and duplicate keys, including duplicates written with escapes.
Blasto uses guarded `JSON.parse` and encodes the resulting list. A printed
`null` means rejection. A valid empty list prints `[]`. A crash or malformed
output fails the test.

The inputs fit within Blasto's [list and text limits](../../docs/language/syntax.md#growable-list-limits).
The comparison covers values and rejection, without checking error wording or speed.
