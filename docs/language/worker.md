# Say hello with a local Worker

[Try the live greeting](https://blasto.dev/cloudflare/). Click **Run on Cloudflare**. A server checks the time in UTC and passes just the hour to a Blasto function. The function runs as WebAssembly and picks a greeting. The server returns the greeting, time and data center code when available. JavaScript updates the page without a reload.

The [cart demo](https://blasto.dev/blasto/#examples) also uses WebAssembly. It runs in your browser. The difference is where the calculation happens. Read [the guide](https://github.com/blastoinc/blasto/blob/main/docs/CLOUDFLARE.md) to compare all three ways to use Blasto on the web.

In the [ticket example](https://github.com/blastoinc/blasto/tree/main/examples/browser), select five tickets. The browser calls `shop.seating(5)` to show **Two rows**. Click **Ask for a price** and the [Worker](https://github.com/blastoinc/blasto/blob/main/examples/browser/server/quote.blasto) checks the count and calculates $20. First generate the page from [page.blasto](https://github.com/blastoinc/blasto/blob/main/examples/browser/page.blasto) with `target/release/blasto run examples/browser/page.blasto -- false > examples/browser/public/index.html`. The ticket desk keeps the price calculation on the server. For a public calculation, the [source preview](cli.md#build-the-same-calculation-for-a-page-and-a-worker) can build both targets from one file. Build the browser helper with `--emit=browser --function seating` and the server’s `@GET` routes with `--emit=worker`. See **Call Blasto from JavaScript** in the [compiler guide](cli.md).

Try your own “Hello, Blasto!” Worker locally without a Cloudflare account.

## Build and start a Worker

Use the [Blasto 0.7.0 source](https://github.com/blastoinc/blasto) with Rust 1.88+, Cargo, rustup and a native linker. Install Node.js 22.19+ with npm to run Wrangler, Cloudflare’s development server. From the project folder, run these commands.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
target/release/blasto build examples/web.blasto --emit=worker --release -o target/hello-worker
npx --yes wrangler@4.176.0 dev --local --config target/hello-worker/wrangler.jsonc
```

Open `http://127.0.0.1:8844/`. You should see this response.

```json
{"message":"Hello, Blasto!"}
```

Press Ctrl+C to stop the server. The build creates a new folder. Choose a different output name if it already exists. Only the last command starts Wrangler. It may download tools on the first run.

## Check before building

From a current checkout, check whether your file and local tools are ready. The greeting example should list `GET /` and `GET /price`.

```sh
target/release/blasto doctor --target=cloudflare-workers examples/web.blasto
```

The check links a built-in greeting in a temporary folder, then type-checks your file for WebAssembly. It runs no application code or tests, downloads nothing and leaves no Worker folder. Plain `blasto doctor` still checks native builds. Node.js and Wrangler are only needed to start the local Worker.

- Add `--json` for agents. Require exit status zero and `ok: true`. The `blasto.doctor.v1` result includes the target and the same routes as `routes.json`. On failure, read `code`, `message` and any source location.
- If the target is missing, run `rustup target add wasm32-wasip1` and check again.
- Use at least one `@GET` route on a value-returning helper. Inputs can be `u8`, `u16` or `u32`. A result can be one of those types or `string`. Keep native packages such as libcurl in the host application. Blasto cannot import packages yet. In the source preview, a route can [call a web service](http.md#use-it-in-a-cloudflare-worker) with `blasto:http`, [read a D1 database](sql.md#use-it-in-a-cloudflare-worker) with `blasto:sql`, [use Workers KV](redis.md#use-it-in-a-cloudflare-worker) with `blasto:redis` or [encrypt text](crypto.md#use-it-in-a-cloudflare-worker) with `blasto:crypto` or [use R2, KV and the Cloudflare API](cloudflare.md) with `blasto:cloudflare`. It can also read files from [Bunny Storage](bunny.md#use-it-in-a-cloudflare-worker), [Dropbox](dropbox.md#use-it-in-a-cloudflare-worker) or [Google Drive](gdrive.md#use-it-in-a-cloudflare-worker), call [PostgreSQL](postgres.md), [MySQL](mysql.md) or [MongoDB](mongodb.md) through a REST gateway, send a message with [Kafka](kafka.md), [RabbitMQ](rabbitmq.md) or [SQS](sqs.md), keep a file in [S3](s3.md) or [R2](r2.md), or use [Supabase](supabase.md), [Firebase](firebase.md), [Auth0](auth0.md), [Clerk](clerk.md), [Datadog](datadog.md), [Sentry](sentry.md) or [PagerDuty](pagerduty.md). It can also call a [service module](services.md) such as `blasto:stripe` or a [web service module](sdks.md) such as `blasto:openweather`. A route can also call [Gmail](gmail.md), [Outlook](outlook.md), [Fastmail](fastmail.md) and the other REST modules. IMAP and SMTP do not run in a Worker. The [core modules](core-modules.md) help with settings, dates and text. The [AWS](aws.md), [Google Cloud](gcp.md), [Azure](azure.md), [DigitalOcean](digitalocean.md), [Memcached](memcached.md), [local file](core-modules.md#files-and-folders), [process](core-modules.md#other-programs) and [shared value](core-modules.md#shared-values) modules do not run in a Worker. A [Rust block](rust-interop.md#where-rust-works) can still do a calculation. The Worker build stops if that block reads files, opens sockets, starts a process or thread, or uses `std::os`. The [market example](syntax.md#import-a-local-calculation) shows how to share a local calculation in a source build. Run `target/release/blasto doctor --target=cloudflare-workers examples/market/main.blasto` to check the entry file and its imports locally.

This check covers local build requirements. Test the compiled Worker separately for request handling and Cloudflare limits.

## Use a shopping cart instead

[The cart](https://github.com/blastoinc/blasto/blob/main/examples/migration/cart.blasto) uses a function imported from PHP. Three $5 items cost $15. Run it on your computer first.

```sh
target/release/blasto run examples/migration/cart.blasto -- 5 3
```

```output
15
```

Build the same file as a Worker.

```sh
target/release/blasto build examples/migration/cart.blasto --emit=worker --release -o target/cart-worker
npx --yes wrangler@4.176.0 dev --local --config target/cart-worker/wrangler.jsonc
```

Open `http://127.0.0.1:8844/cart?price=5&quantity=3` to get `{"total":15}`. Change `quantity` to `0` for an empty cart. The total should be zero. You can also [serve the same file natively](web.md) with `target/release/blasto serve examples/migration/cart.blasto` on port 3000.

## What Blasto builds

The compiler uses your `@GET` declarations and checks the entire file, including `main`. The Worker calls the route handler for each request. It does not run your command-line entry point.

- `program.wasm` contains the compiled handlers in a single WebAssembly module.
- `worker.mjs` accepts requests, checks inputs, calls the module and returns JSON.
- `routes.json` lists each path, response field and input limit for agents. In the [source preview](web.md#limit-a-get-input), a parameter can also include a positive `min`. If omitted, the minimum is zero.
- `wrangler.jsonc` configures local development on `127.0.0.1:8844`.

The [offline SDK](sdk.md) can build these files with `./bin/blasto`. Node.js is needed for the Wrangler commands. The [example tests](https://github.com/blastoinc/blasto/tree/main/examples/worker) cover the supported routes locally. Use trusted programs. There is no CPU limit for a handler in the adapter. The live greeting runs a single reviewed handler. Check production limits and performance for your own application.
