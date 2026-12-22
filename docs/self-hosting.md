# Where to run Blasto apps and the Blasto Inc suite

You can try a [local Cloudflare Worker](language/worker.md) or package a [native Blasto program in Docker](../examples/docker/README.md) today.

**Option 2 is a deployment plan.** The shared suite installer and native Node.js adapters described below are proposed. Installing the suite and publishing an app are separate decisions.

## Cloudflare Workers

Run the app in your Cloudflare account. Keep platform bindings in the Worker adapter so business rules can run on other hosts. Set `upload_source_maps = false` in the Wrangler TOML configuration to keep source maps out of the upload.

## Self-hosted Node.js and Docker

Run the Node.js service directly or in Docker on a VPS, on AWS or in a Kubernetes cluster. Select native adapters through deployment configuration. The server should work without a Cloudflare account or a Workers emulator.

| Need | Single machine | Shared across replicas |
| --- | --- | --- |
| App data | SQLite on a persistent volume | Postgres |
| Uploaded files | Local disk outside the container | S3 or MinIO |
| Outgoing mail | SMTP | SMTP |

Keep databases and uploads across upgrades. Use multi-stage Docker builds to compile and package the app. Strip debug symbols from native binaries and minify JavaScript. Copy only runtime dependencies, application files and required license notices into the final image. Supply credentials at runtime.

## One-click local machine install

The same installer would set `BLASTO_LOCAL_MODE=true` and bind services to loopback. Choose plain `http://localhost` or use bundled Caddy with `tls internal` for `https://*.localhost`. For HTTPS, trust Caddy’s local certificate authority on the machine using the browser.

By default the installer would automatically register a local Blasto worker to run approved AI tasks. Use an API key for Claude, Codex or Grok, or an existing host CLI login where supported. Keep credentials on the host. Registration alone never authorizes model calls. Pass `--no-worker` to skip worker installation and registration.

## Commercial suite licenses

Commercial Blasto Inc services must verify the Ed25519 signature with a trusted public key before granting licensed access on any host, including local machines. Deny access if the license is missing or verification fails. For a verified `suspended_unpaid` status, return HTTP `402` with code `LICENSE_SUSPENDED` before performing the operation. Preserve all customer data and restore access when a valid active license is verified.

Blasto itself remains [MIT licensed](../LICENSE). Building or running your own Blasto app requires no commercial suite license.
