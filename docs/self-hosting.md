# Where to run Blasto apps

You can try a [local Cloudflare Worker](language/worker.md) or package a [native Blasto program in Docker](../examples/docker/README.md) today.

**Option 2 is a deployment plan.** The native Node.js adapters described below are proposed.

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

## License

Blasto is [MIT licensed](../LICENSE). Building or running your own Blasto app requires no commercial license.
