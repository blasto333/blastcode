# Quick start

Save this as `main.blasto`. It calculates how many seats are left after a booking.

```blasto
fn remaining(seats: u32, booked: u32) -> u32 !pure {
    seats - booked
}

fn main() {
    print(remaining(120, 85))
}
```

```output
35
```

For the [Linux x64 offline SDK](https://blasto.dev/docs/sdk.md), use `./bin/blasto` directly. For a standard installation, install [Rust](https://rustup.rs/) 1.88+ and a native linker. If you use npm with Node.js 22+, run `npm install --global blasto@0.2.1` on a [supported host](https://github.com/blasto333/blasto#install-with-npm-or-homebrew). Keep Rust installed.

```sh
blasto --version
blasto doctor
blasto check main.blasto --json
blasto run main.blasto
```

`check` prints `{"ok":true}` on success. The last command runs the program. With Blasto 0.2.1 or later you can also type `blasto main.blasto`.

## Before generating code

- Match the installed compiler. Use `blasto run file.blasto` on 0.2.0. Only the **0.3.0 source preview** supports `test`, `replay`, `doc`, `@GET` and `serve`.
- Write one `.blasto` file with one `fn main()`. Helpers use typed parameters and return their last expression without a semicolon. Use `print` only in `main`.
- Use integers or static strings. Limit web code to the preview’s typed local GET routes. Branching, loops, arrays, imports, outbound HTTP and user-defined async functions are unavailable. The roadmap contains proposed syntax.
- Check the saved file with `--json`. If it fails, fix the first error and check again. Compare program output with an independent expectation. Test boundary cases such as zero seats. Booking more seats than are available causes unsigned subtraction to fail.

## Get the preview

From a local [Blasto checkout](https://github.com/blasto333/blasto) on `main`, run the following commands. Use `target/release/blasto.exe` on Windows. The build stays local and preserves any installed version.

```sh
cargo build --release --locked
target/release/blasto --version
```

For more detail, open [syntax](https://blasto.dev/docs/syntax.md), [compiler commands](https://blasto.dev/docs/cli.md), [source documentation](https://blasto.dev/docs/documentation.md), [local HTTP routes](https://blasto.dev/docs/web.md) or [tests and repair](https://blasto.dev/docs/repair.md). An agent can fetch the [complete guide](https://blasto.dev/llms-full.txt) in one request.
