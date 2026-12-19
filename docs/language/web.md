# Local HTTP routes

Use the **Blasto 0.3.0 source preview** for local development. The published npm 0.2.1 package does not include `@GET` or `serve`. For a standard build, install Rust 1.88+, Cargo and a native linker. The first server build downloads any missing crates at locked versions and stores them in Cargo's cache. Alternatively, use the [offline SDK](https://blasto.dev/docs/sdk.md) with `./bin/blasto` and skip the toolchain setup. The native server needs neither Node.js nor WebAssembly.

## Serve two functions

The following program is `examples/web.blasto` in the checkout. A normal run calls `main` and prints the price in cents.

```blasto
/// Return the greeting for the home page.
@GET "/" -> message
fn hello() -> str !pure {
    "Hello, Blasto!"
}

/// Round the discounted price down to whole cents.
/// The caller supplies a percentage from 0 through 100.
@GET "/price" (pct <= 100) -> cents
fn price(cents: u32, pct: u8) -> u32 !pure {
    checked_u32((u64(cents) * (100 - u64(pct))) / 100)
}

test hello() == "Hello, Blasto!"
test price(101, 50) == 50
test price(101, 0) == 101
test price(101, 100) == 0
test price(4000000000, 25) == 3000000000

/// Show the price for a 101-cent item at half off.
fn main() {
    print(price(101, 50))
}
```

```output
50
```

From the checkout root, build the CLI, check the program, run its tests and start the server.

```sh
cargo build --release --locked
target/release/blasto check examples/web.blasto --json
target/release/blasto test examples/web.blasto
target/release/blasto serve examples/web.blasto --port 3000
```

Wait for `Listening on http://127.0.0.1:3000` on stdout. In another terminal, try the greeting.

```sh
curl -sS 'http://127.0.0.1:3000/'
```

```json
{"message":"Hello, Blasto!"}
```

Quote the price URL so the shell passes both parameters to curl.

```sh
curl -sS 'http://127.0.0.1:3000/price?cents=101&pct=50'
```

```json
{"cents":50}
```

The HTTP adapter validates the percentage before calling `price`. The function widens the multiplication to 64 bits and divides last. Direct function calls, including tests, must supply a valid percentage themselves.

## Generate a route

```text
route = "@GET" path [ "(" parameter "<=" decimal ")" ] [ "->" field ]
```

- Put any `///` documentation above the annotation. Follow the annotation with one helper explicitly marked `!pure`. Keep exactly one `fn main()` in the file. Serving skips both `main` and the tests.
- Give each route a unique double-quoted literal path. Use `"/"` or one or more slash-prefixed segments, such as `"/v1/item-price"`. Each segment must match `[A-Za-z0-9_-]+`. Exclude dots, empty segments and trailing slashes.
- Use zero or more parameters of type `u8`, `u16` or `u32`. Send each name exactly once in the query string with an unsigned decimal value. Write names and values as raw ASCII without percent encoding. The optional bound caps one named parameter at an inclusive maximum.
- Return `u8`, `u16`, `u32` or `str`. A successful request returns a JSON object with one field. The annotation's `->` names that field, which defaults to `result`. The function's `->` gives the return type.

## Inspect routes as JSON

Read the [generated route metadata](https://blasto.dev/docs/routes.json) before constructing requests. To regenerate it locally, run the following command.

```sh
target/release/blasto doc examples/web.blasto --json
```

Each entry in `functions` for an annotated helper includes a `route` object. Ordinary helpers and `main` omit it. For `price`, the parameter maxima reflect the `u32` range for `cents` and the explicit cap for `pct`.

```json
{
  "method": "GET",
  "path": "/price",
  "field": "cents",
  "result": "u32",
  "params": [
    { "name": "cents", "max": 4294967295 },
    { "name": "pct", "max": 100 }
  ]
}
```

## Build a standalone server

```text
blasto serve [file] [--port 3000] [--release]
blasto build [file] --emit=server [--release] [-o path]
```

`serve` builds and starts a native executable. Its default name is the source stem plus `-server` in the usual output directory. Windows adds `.exe`. To keep the executable and launch it yourself, stop the running server with Ctrl+C, then run these commands.

```sh
target/release/blasto build examples/web.blasto --emit=server --release -o target/web
./target/web --port 3000
```

`serve` and `build --emit=server` default to `src/main.blasto` when the file is omitted. Use `--release` to optimize the server. Server builds support only the host platform and reject `--target`. The executable runs with the usual system libraries and needs no Blasto or Rust installation.

Both `serve` and the standalone executable listen on `127.0.0.1` only and default to port 3000. For automated checks, pass `--port 0` to either one and read the actual URL from the startup line.

## Request failures and limits

- `400` covers invalid requests, including missing, malformed, repeated, unexpected or out-of-range parameters. For example, `pct=101` exceeds the declared maximum.
- `404` means the path has no route.
- `405` means the method is unsupported. Only GET is available.
- `500` indicates a handler panic, such as arithmetic overflow.

The Rust adapter uses Hyper and a single Tokio event loop for HTTP/1. It handles up to 64 simultaneous connections and closes each connection after sending a response. The five-second I/O timeout does not limit CPU time. A long calculation can delay every request. Use trusted programs locally. This preview does not provide public hosting or Cloudflare Workers deployment.
