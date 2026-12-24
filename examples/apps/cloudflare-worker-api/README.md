# Print a code for a cafe order

Send an order number to a Cloudflare Worker and get a code for the pickup label. Each code holds the cafe name, today's UTC date and the order number. Anyone can read or make a code. Use it for sorting orders only.

## Build from source

This example uses the Blasto source preview. Start at the repository root with Rust 1.88 or newer, rustup, Cargo, a native linker and Node.js 22.19 or newer with npm. The first build can download dependencies.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
blasto="$(realpath "${CARGO_TARGET_DIR:-target}/release/blasto")"
cd examples/apps/cloudflare-worker-api
"$blasto" check src/main.blasto
"$blasto" test src/main.blasto
"$blasto" doctor --target=cloudflare-workers src/main.blasto
"$blasto" build src/main.blasto --release --emit=worker -o build
```

The two tests check the JSON before encoding. The build creates a Worker adapter and WebAssembly program in `build/`. Move that folder aside before rebuilding.

## Run locally

No Cloudflare account or secret is needed. From this folder run

```sh
npx --yes wrangler@4.176.0 dev --local --config wrangler.toml --port 8787
```

In another terminal, try these requests.

```sh
curl http://127.0.0.1:8787/cafe
curl 'http://127.0.0.1:8787/label?order=7'
curl -i 'http://127.0.0.1:8787/label?order=0'
```

The first reply is `{"name":"Elm"}`. Set the public text variable `CAFE_NAME` in [wrangler.toml](wrangler.toml) to change it. The [Blasto program](src/main.blasto) uses Elm if the variable is missing.

The second reply has a `code` field. Decode it with Node.js to check the date and order.

```sh
node -e "fetch('http://127.0.0.1:8787/label?order=7').then(r => r.json()).then(r => console.log(Buffer.from(r.code, 'base64url').toString()))"
```

On June 1, 2026 UTC this prints `{"cafe":"Elm","day":"2026-06-01","order":7}`. The Worker creates no orders and stores no data. It accepts numbers from 1 through 999, so the third request returns HTTP 400 with `{"error":"invalid_request"}`. Press Ctrl+C in the first terminal to stop.

## Prepare a deployment

Use a unique Worker name in `wrangler.toml` and review the public cafe name. The example disables workers.dev and preview URLs. Configure a route you control if you want a public endpoint. Check the bundle locally first.

```sh
npx --yes wrangler@4.176.0 deploy --dry-run --config wrangler.toml
```

Only with approval to publish, sign in to the intended Cloudflare account with `npx --yes wrangler@4.176.0 login` and run `npx --yes wrangler@4.176.0 deploy --config wrangler.toml`.
