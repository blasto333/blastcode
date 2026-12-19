# Send a server alert to Blasto

Suppose counting seats fails three times. Save one small incident for review. Ten more copies of the same alert leave the same file in place.

This preview needs the **latest development checkout**, Linux or macOS and Node.js 22+. Intake never fetches a repository, runs an alert command, calls a model or changes a service. An operator must approve a separate repair.

## How it fits together

1. A server reports a problem. Send it here with [a webhook](#connect-a-sender) or [a filtered batch from your cloud account](CLOUD.md). Run this receiver separately from your app.
2. The receiver saves a short incident. Repeated alerts for the same problem share one file. Keep model keys and GitHub login off this machine.
3. On your trusted repair machine, [connect AI and GitHub](../../docs/language/connect.md). Give the job access to the same private queue. [Preview one crash](QUEUE.md) first. Only an approved job with a test that repeats the math error can request a draft. You decide what ships.

## Replay a crash offline

An empty cart should cost $0. Our [sample cart](empty-cart.blasto) divides the price by the number of items. With zero items it crashes. You can repeat the bug with a made-up $5 item. No customer order is needed.

Start at the repository root with the **latest checkout after 0.4.0**, Rust 1.88+, a linker and Node.js 22+. The first two commands set up the tools. The last runs offline.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
target/release/blasto fix examples/alerts/empty-cart.blasto --reply examples/alerts/empty-cart-reply.json
```

Look for `division by zero`, then `All 2 tests passed on native and WebAssembly.` Blasto tries the [saved suggestion](empty-cart-reply.json) to multiply instead. It checks an empty cart and three $5 items. It makes no AI call and leaves the file unchanged. Add `--json` for an agent to read the failure, proposed change and results.

For your own math bug, write a small test with invented values and the answer you expect. The alert identifies the function that failed. It cannot reconstruct the customer's request. Check that your test repeats the same problem before asking AI for a fix. Keep real orders, customer details and logs out of the example.

## Follow a crash to a draft

This [practice run](test-pipeline.py) starts a real local server and sends it an invented order. Blasto saves an alert and checks the same offline example. A local program supplies the AI reply. A stand-in for GitHub records the draft.

After the setup above, use Linux, Git and Python 3.11+. The first command may download server libraries. The second works offline.

```sh
target/release/blasto build examples/alerts/empty-cart.blasto --emit=server -o target/example-cart
python3 -I examples/alerts/test-pipeline.py target/release/blasto
```

Expect one simulated draft even when the alert arrives twice. A separate preview returns $0 for an empty cart and $15 for three $5 items. The original server still has the bug. Nothing is deployed. The exercise uses a temporary project with no login or model key.

## Try the local example

Build Blasto with `cargo build --release --locked` at the repository root. Run these commands from the folder containing the sample files. The revision below is synthetic.

```sh
../../target/release/blasto alerts --stdin --service demo --handler seats \
  --revision 0123456789abcdef0123456789abcdef01234567 \
  --queue ./incidents < watch.jsonl
```

Expect three files. Each contains only the incident type, service, handler and revision, plus the schema name. For example, [the sample webhook](webhook.json) results in the following line.

```json
{"schema":"blasto.incident.v1","service":"demo","handler":"seats","revision":"0123456789abcdef0123456789abcdef01234567","event":"panic"}
```

Choose the service, the Blasto function and the exact commit that built the running program. Use one private queue per deployment and handler. The process creates the final directory with mode 0700 if needed. Pick an existing, trusted parent directory you control. Each file is mode 0600 and named with the SHA-256 of the exact JSON line including its final newline, followed by `.json`. Keep the file to suppress retries. Moving or deleting it permits that incident to be saved again. Retire old queues under your own retention policy.

For a live local stream, send only the server's `blasto.watch.v1` JSON lines for this handler to standard input. The server caps reports at ten per event per handler in a one-minute window. The operator supplies service and revision because the watch records omit them. A slow record can include `elapsed_us` and `budget_ms`. A repeated failure can include `count` equal to 3. Intake discards these metrics. Mixed logs, unknown handlers or invalid lines stop the stream. Earlier valid incidents remain.

## Connect a sender

1. Put a fresh secret of 32 random bytes encoded as 64 lowercase hexadecimal characters into `BLASTO_ALERT_TOKEN` using your secret manager. Store the same value in the sender's private credential store. Keep it out of arguments, JSON, logs and Git.
2. Start the receiver below. It listens only on `127.0.0.1`. Change `--listen` if an OpenTelemetry collector already uses port 4318.
3. For a remote sender, use an operator-managed HTTPS proxy with a valid certificate. Forward only the required POST path, preserve the authorization header and set a 64 KiB body limit. Disable request body and authorization logging. Restrict sender access and rate-limit at the proxy. The loopback server alone has no public URL or TLS.
4. Keep each notification tied to this deployment's exact service, handler and revision. Send only firing notifications. Disable recovery, reminder and test messages on this production destination. Test with a separate queue and synthetic data first.

```sh
../../target/release/blasto alerts --service demo --handler seats \
  --revision 0123456789abcdef0123456789abcdef01234567 \
  --queue ./incidents --listen 4318
```

All three formats require these HTTP headers. Replace the placeholder using a protected sender secret.

```http
Content-Type: application/json
Authorization: Bearer <BLASTO_ALERT_TOKEN>
```

### OpenTelemetry

Configure a filtered OTLP/HTTP JSON Logs export to `POST /v1/logs`. For a collector on the same machine the full URL is `http://127.0.0.1:4318/v1/logs`. Use uncompressed JSON. [otlp.json](otlp.json) shows the complete accepted format.

- Keep the `resourceLogs[].resource.attributes` entry `service.name`.
- Keep `scopeLogs[].logRecords[].severityNumber` from 17 through 24 and the string attributes `blasto.handler`, `blasto.revision` and `blasto.event`.
- Strip every other field before sending, including resource metadata, scope descriptions, message bodies, timestamps, stack traces and request IDs. An ordinary unfiltered export will be rejected. A single invalid record rejects the entire batch before any write.

### New Relic

Create a webhook destination for `POST https://alerts.example.com/newrelic` using your proxy hostname. Set bearer authentication to the sender secret and JSON content type. In the workflow, filter to the matching panic condition, service, handler and build revision. Trigger on activation only. Use [webhook.json](webhook.json) as the custom notification payload instead of the default issue details.

### Datadog

Configure a webhook for `POST https://alerts.example.com/datadog`. Set the custom JSON payload to [webhook.json](webhook.json). Set custom headers as below. Use a private header variable in the sender for the placeholder.

```json
{"Content-Type":"application/json","Authorization":"Bearer <BLASTO_ALERT_TOKEN>"}
```

Notify this webhook only for the matching alert state, service, handler and build revision. If your sender cannot store an authorization header privately, use an authenticated operator relay.

Both custom webhooks use the same four fields. This example describes a panic. Bind other conditions to `repeated_500` or `slow` as appropriate. The payload is a template for one fixed mapping. Update its revision and the sender filter on every deployment. Never copy a free-form alert message into these fields.

```json
{"service":"demo","handler":"seats","revision":"0123456789abcdef0123456789abcdef01234567","event":"panic"}
```

## Limits and verification

Each process accepts one mapping. Identifiers permit ASCII letters, digits and underscores up to 64 characters. A handler cannot start with a digit. A service starts with a letter or digit and can also contain dots and hyphens. Revisions are 40 lowercase hexadecimal characters.

- Maximum 64 KiB per HTTP request or local line, 64 records per OTLP batch and three distinct incident files per mapping. Retries cannot overwrite an existing file.
- HTTP allows 32 concurrent connections, 8 KiB headers, 5 seconds of inactivity and 10 seconds per request. Authenticated requests share a burst of 30 and replenish at one per second. Retries also count.
- HTTP 200 means saved or already present. Check 400 for shape or mapping errors, 401 for authentication, 413 for size, 415 for content type or compression, 429 for rate limits and 503 for queue errors. Use bounded retries and backoff. The receiver writes no raw requests or per-alert messages to logs.

Run `python3 test-intake.py ../../target/release/blasto` with the source CLI to test local ingestion, simulated provider requests, rate limits, private file permissions, redaction and deduplication. The test uses loopback and never contacts a provider.
