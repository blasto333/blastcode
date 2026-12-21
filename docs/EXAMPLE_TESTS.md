# Test the examples in your documentation

Your tour bus has three paying guests and a guide who rides free. Booking three seats would leave the guide behind. Your rule is **one seat per rider**.

Count the guide as `staff`. Write the expected total of four above the function so the next person who changes the calculation can check it.

Build from the latest checkout with `cargo build --release --locked`. Save this file as `tickets.blasto`.

```blasto
/// Count one seat per person.
/// test(seats(3, 1) === 4);
function seats(guests: u32, staff: u32): u32 {
    return guests + staff;
}

function main(): void {
    console.log(seats(3, 1));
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

- Put one example per line. Start with `/// test(` and call the helper directly below the comment block. For a web handler, put the block above `@GET`. A blank line or a regular `//` comment breaks the connection.
- Use literal numbers, strings or booleans for the inputs and expected answer. Leave out calculations, nested calls and trailing comments.
- Only `test --doc` runs these examples. It skips `main` and ordinary tests. Run `test` separately for tests written outside comments. The `doc` command displays examples as text.
- Run trusted programs only. This command runs the helper on your machine. It never calls an AI model, edits the source or adds examples to repair requests.

## Check the same example on WebAssembly

Install Node.js 22+ and the Rust WASI target. Restore `4` as the expected answer first.

```sh
rustup target add wasm32-wasip1
target/release/blasto test tickets.blasto --doc --target wasm32-wasip1 --json
```

Expect `"ok":true` and one test. If the answer is wrong, the report includes the original comment line. Add `--coverage` to count helper calls or `--release` to optimize the test build. The current Docker SDK does not support `--doc` with `--isolate`.

What if someone changes the calculation to `guests + 1`? The first test still passes. Add `/// test(seats(4, 2) === 6);` just below the first test and run `target/release/blasto test tickets.blasto --doc` again. Four guests and two guides need six seats. The shortcut gives them only five.
