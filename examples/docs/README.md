# Docs examples

These small programs show core syntax and a few `blasto:*` modules. The [docs generator](../../docs/language/generated.md) checks them.

From the repository root, after `cargo build --release --locked`:

```sh
target/release/blasto run examples/docs/seats.blasto
target/release/blasto test examples/docs/seats.blasto --doc
target/release/blasto run examples/docs/path.blasto
```

`seats.blasto` prints `4`. `path.blasto` prints `cafe/menu.txt` and then `txt`.

Examples that need a database, network or secret are type-checked. The generator runs only the programs that work offline with sample inputs.
