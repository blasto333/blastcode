# Say hello with a local Worker

Open a page in your browser and see `{"message":"Hello, Blasto!"}`. The Worker runs on your computer. You don’t need a Cloudflare account.

## Build and run

From the project folder, use Rust 1.88+ with Cargo and rustup, a native linker and Node.js 22.19+. The first run may download tools.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
node examples/worker/build.mjs
npx --yes wrangler@4.176.0 dev --local --config examples/worker/build/wrangler.jsonc
```

Open [http://127.0.0.1:8844/](http://127.0.0.1:8844/) in your browser. The greeting comes from `hello()` in [web.blasto](../web.blasto). Press Ctrl+C when you’re done.

## How the example works

Blasto now generates the complete Worker. To build it yourself in a new folder, run this command from the project root.

```sh
target/release/blasto build examples/web.blasto --release --emit=worker -o my-worker
```

Blasto writes `worker.mjs`, `program.wasm`, `routes.json` and `wrangler.jsonc`. The Worker checks the request and calls the selected Blasto function in a fresh WebAssembly instance. Both routes share one compiled program.

The [example build script](build.mjs) runs that compiler command in a temporary folder and copies the files to `examples/worker/build/`. If the files have changed, move the old build folder aside and run the script again.

## Optional checks

Keep Wrangler running and open a second terminal. The first command checks the generated Worker in Node. The second sends requests to Wrangler on your computer.

```sh
node examples/worker/test.mjs
node examples/worker/test.mjs --local
```

Both tests check the greeting, 606 prices, invalid requests and HTTP status codes. The first command also builds the [menu](../menu.blasto) separately and checks that the Worker and CGI give the same six replies as the standalone server. Use trusted programs only. The Worker runs each calculation synchronously. This example tests local execution only.
