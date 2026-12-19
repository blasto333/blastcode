# Say hello with a local Worker

Open a local page in your browser and see `{"message":"Hello, Blasto!"}`. Everything runs on your computer. You don’t need a Cloudflare account.

## Start the example

Use a source checkout, Rust 1.88+ with Cargo and rustup, a native linker and Node.js 22.19+. Run these commands from the project folder.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
node examples/worker/build.mjs
```

Start Wrangler, the local Cloudflare development server. The first run may download Wrangler.

```sh
WRANGLER_SEND_METRICS=false npx --yes wrangler@4.176.0 dev --local --config examples/worker/wrangler.jsonc
```

Once the server starts, open [http://127.0.0.1:8844/](http://127.0.0.1:8844/) in your browser. The greeting comes from `hello()` in [web.blasto](../web.blasto). When you’re done, press Ctrl+C to stop the server.

## Optional checks

With the server still running, open a second terminal in the project folder. The first command checks the example without using the server. The second checks the running Worker.

```sh
node examples/worker/test.mjs
node examples/worker/test.mjs --local
```

Both tests check the greeting and a second route that calculates discounts. They verify 606 prices, malformed queries, range limits and HTTP status codes.

## How it works

[build.mjs](build.mjs) reads `blasto doc examples/web.blasto --json`. For each annotated helper it replaces the final simple `main` in a temporary copy with a typed command that calls that helper and prints its result. The build writes one release module per route, static Wasm imports and route metadata to ignored `build/`. Rebuild after changes to the sample or compiler.

[worker.mjs](worker.mjs) imports the precompiled modules. The [adapter](adapter.mjs) validates the URL and raw query, then passes the values as command arguments in declaration order. Each request gets a fresh instance with empty environment and stdout only. The JSON field name and result type come from the annotation and function signature.

Use only the trusted sample. This narrow WASI Preview 1 host has no filesystem, network imports or CPU isolation. The host may normalize paths before the adapter sees them. Local tests establish no hosted deployment, production performance or compatibility with other WASI programs.
