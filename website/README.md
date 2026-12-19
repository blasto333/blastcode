# Blasto website

Cloudflare Workers Static Assets serves only [public/](public/). The page, fonts, scripts, and demos are self-hosted. The browser runs three precompiled WebAssembly programs through [runner.js](public/runner.js), a minimal WASI Preview 1 host. No source code is sent to a compilation service.

## Build the demos

Run all commands from the repository root. Use Rust 1.88 or newer with rustup, Cargo and a host linker, plus Node.js 22.19+ with npm.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
node website/build-demos.mjs
node website/test-demos.mjs
```

The script builds and runs the checked-in examples locally. It writes three `.wasm` files and an `index.json` with the source, generated Rust, and native output to `website/public/demos/`. This directory is ignored by Git. Regenerate it on a fresh checkout and after compiler or example changes.

## Check before deployment

Run a local dry run to validate the configuration and collect the static assets. It does not upload files or change DNS.

```sh
npx --yes wrangler@4.176.0 deploy --dry-run --config website/wrangler.jsonc
```

To test the site with Cloudflare’s local asset server, run the following command.

```sh
npx --yes wrangler@4.176.0 dev --local --config website/wrangler.jsonc
```

Open the local URL printed by Wrangler. Run each example and compare its output to the corresponding `output` in `/demos/index.json`. Check that `/missing-page` returns HTTP 404 with a link home. The [security headers](public/_headers) allow WebAssembly compilation through `'wasm-unsafe-eval'` and block inline scripts and styles.

CI builds and tests the examples on Linux and archives the complete static site as `blasto-dev`. The checked-in Inter and Space Grotesk Latin variable fonts are distributed with their SIL Open Font Licenses in [public/fonts/](public/fonts/). The source for each example and matching native output are visible in the generated index.

## Production target

[wrangler.jsonc](wrangler.jsonc) maps the `blasto-dev` Worker to the apex domain `blasto.dev`. The `workers.dev` subdomain and preview URLs are disabled. A production deployment requires an active Cloudflare zone and an authorized account. Check existing DNS records and routes before publishing because a Workers custom domain manages DNS and TLS for the hostname.
