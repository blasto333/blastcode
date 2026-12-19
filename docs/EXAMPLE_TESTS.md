# Test the examples in your documentation

Three guests and one staff member need four seats. Write the example above the function so anyone reading the code can see what it should do. Blasto can check that example for you.

**Source preview after 0.4.0.** Build from the latest checkout with `cargo build --release --locked`. Save this file as `tickets.blasto`.

```blasto
/// Count one seat per person.
/// test seats(3, 1) == 4
fn seats(guests: u32, staff: u32) -> u32 {
    guests + staff
}

fn main() {
    print(seats(3, 1))
}
```

```output
4
```

Use `doc` to read the example. Use `test --doc` to run it.

```sh
target/release/blasto doc tickets.blasto
target/release/blasto test tickets.blasto --doc
```

The second command prints `1 passed, 0 failed`. Try changing the expected answer from `4` to `5`. The test points to line 2 and reports the actual answer, `4`.

## Which examples run?

- Put one example per line. Start with `/// test ` and call the helper directly below the comment block. For a web handler, put the block above `@GET`. A blank line or a regular `//` comment breaks the connection.
- Use literal numbers, strings or booleans for the inputs and expected answer. Leave out calculations, nested calls, final semicolons and trailing comments.
- Only `test --doc` runs these examples. It skips `main` and ordinary tests. Run `test` separately for tests written outside comments. The `doc` command displays examples as text.
- Run trusted programs only. This command runs the helper on your machine. It never calls an AI model, edits the source or adds examples to repair requests.

## Check the same example on WebAssembly

Install Node.js 22+ and the Rust WASI target. Restore `4` as the expected answer first.

```sh
rustup target add wasm32-wasip1
target/release/blasto test tickets.blasto --doc --target wasm32-wasip1 --json
```

Expect `"ok":true` and one test. If the answer is wrong, the report includes the original comment line. Add `--coverage` to count helper calls or `--release` to optimize the test build. The current Docker SDK does not support `--doc` with `--isolate`.
