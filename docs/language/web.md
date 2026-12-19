# Local HTTP routes

Serve a greeting from your computer. Save this as `greeting.blasto` in the [Blasto checkout](https://github.com/blasto333/blasto).

```blasto
/// Return the greeting for the home page.
@GET "/" -> message
fn hello() -> str !pure {
    "Hello, Blasto!"
}

fn main() {
    print(hello())
}
```

```output
Hello, Blasto!
```

Running the program calls `main` and prints the greeting. Serving it calls `hello` whenever a browser requests `/`. The word `message` names the field in the JSON response.

## Start the server

Use the **0.3.0 source preview** with Rust 1.88+, Cargo and a native linker. The first server build downloads any missing HTTP libraries. From the repository root, run these commands.

```sh
cargo build --release --locked
target/release/blasto run greeting.blasto
target/release/blasto serve greeting.blasto --port 3000
```

With the [offline Linux x64 SDK](https://blasto.dev/docs/sdk.md), skip the Cargo step and use `./bin/blasto` in place of `target/release/blasto`.

Wait for `Listening on http://127.0.0.1:3000`. Open that address in your browser or run this command in another terminal.

```sh
curl -sS http://127.0.0.1:3000/
```

```json
{"message":"Hello, Blasto!"}
```

Stop the server with Ctrl+C.

## Build a standalone server

Save the server as a program you can run again. The executable needs the usual system libraries on a compatible machine. It runs without Blasto, Rust or Node.js.

```sh
target/release/blasto build greeting.blasto --emit=server --release -o target/greeting
./target/greeting --port 3000
```

## Inspect routes as JSON

Run `target/release/blasto doc greeting.blasto --json`. In `functions`, find `hello` and read its `route` object. This route takes no inputs.

```json
{
  "method": "GET",
  "path": "/",
  "field": "message",
  "result": "str",
  "params": []
}
```

Ordinary functions and `main` omit `route`. The [repository example](https://github.com/blasto333/blasto/blob/main/examples/web.blasto) includes a second route with inputs. Its [generated JSON](https://blasto.dev/docs/routes.json) lists each parameter's `name` and inclusive `max`.

## Route reference

```text
route = "@GET" path [ "(" parameter "<=" decimal ")" ] [ "->" field ]
```

- Put `///` comments above `@GET`. Place the annotation immediately before a helper marked `!pure`. Keep one `main`. Serving skips `main` and the tests.
- Use a unique double-quoted path. Start with `/` and separate segments with slashes. Each segment must match `[A-Za-z0-9_-]+`. Only the root path can end in a slash.
- Accept zero or more `u8`, `u16` or `u32` parameters. Pass each name once in the query string with unsigned decimal digits. Use raw ASCII without percent encoding. The optional bound limits one named parameter.
- Return `u8`, `u16`, `u32` or `str`. The function's `->` gives the type. The annotation's `->` names the single response field, which defaults to `result`.

## Request failures and limits

- `400` means an input was missing, repeated, unexpected, malformed or out of range.
- `404` means no route matched the path.
- `405` means the request used a method other than GET.
- `500` means the handler failed, for example on integer overflow.

`serve` and `build --emit=server` default to `src/main.blasto`. They accept `--release` and reject `--target`. The server listens only on `127.0.0.1`. The default port is 3000. For automated checks, pass `--port 0` to `serve` or the saved executable and read the address from its startup line.

Use trusted programs locally. The server handles up to 64 concurrent HTTP/1 connections, closing each after one response. The five-second timeout applies to network activity. A long calculation can delay all requests.
