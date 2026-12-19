# Say hello with a local Worker

Open a page in your browser that says “Hello, Blasto!” using the [Worker example](https://github.com/blasto333/blasto/tree/main/examples/worker). A Worker handles web requests. This one runs on your computer without a Cloudflare account.

## Start the example

Use the Blasto source checkout, Rust 1.88+ with Cargo and rustup, a native linker and Node.js 22.19+. Run these commands from the project folder. The last command starts Wrangler, Cloudflare’s local development server. The first run may download tools.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
node examples/worker/build.mjs
npx --yes wrangler@4.176.0 dev --local --config examples/worker/wrangler.jsonc
```

Open `http://127.0.0.1:8844/` in your browser. You should see this reply.

```json
{"message":"Hello, Blasto!"}
```

Press Ctrl+C in the terminal to stop the server.

## How it works

The greeting comes from the same `hello()` function in `examples/web.blasto` as the [native HTTP example](https://blasto.dev/docs/web.md). The build script compiles it to WebAssembly. Each request runs a fresh copy, then the Worker puts the greeting in a JSON response.

This source preview supports the trusted sample. It has only been tested locally. The [example guide](https://github.com/blasto333/blasto/tree/main/examples/worker) includes optional checks and implementation details.
