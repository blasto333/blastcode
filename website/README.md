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

### Publish with GitHub Actions

Create an [account API token](https://dash.cloudflare.com/?to=/:account/api-tokens) for the Cloudflare account containing `blasto.dev`. Restrict the zone permissions to `blasto.dev` and choose a short expiry. The workflow looks up the account ID from the active zone.

| Scope | Permission | Access |
| --- | --- | --- |
| Account | Workers Scripts | Edit |
| Zone | Workers Routes | Edit |
| Zone | Zone | Read |
| Zone | DNS | Read |

Store the token as the [Actions repository secret](https://github.com/blasto333/blasto/settings/secrets/actions/new) `CLOUDFLARE_API_TOKEN`. Keep it out of commits and chat. The account permission can deploy Workers across the selected account. Revoke the token after deployment if ongoing access is unnecessary.

Run [Publish blasto.dev](https://github.com/blasto333/blasto/actions/workflows/website.yml) from `main`. With **Deploy** unchecked it compiles all three programs, compares WebAssembly with native output and checks Wrangler packaging without Cloudflare credentials. Check **Deploy** to publish.

[deploy.mjs](deploy.mjs) checks the active zone, Worker routes, apex address records and existing custom domain before publishing. It uploads the assets with Wrangler and attaches only the apex using Cloudflare's single-domain API. It stops on a conflicting site. If a first deployment uploads the Worker but fails during hostname setup, check that the Worker is this build before attaching the domain in Cloudflare. [verify-live.mjs](verify-live.mjs) then checks HTTPS, the content security policy, the missing-page response and the released files against the build. DNS and certificate issuance can take longer than this check. Retry the verification separately if needed.
