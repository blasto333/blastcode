# Check a sandbox connection

Run this from the repository root with a trusted checkout.

```sh
cargo test --test live_sandbox -- --nocapture
```

With no sandbox settings, each test runs `blasto check` and prints that it
skipped the live test. This checks all six programs without contacting any
service. Cargo may need to download build dependencies on the first run.

To try one service, supply its settings through a private local environment
and run the same command again. A missing setting skips the live call.
An empty setting or a non-test Stripe key fails the test.
For each configured service, the test builds a native program, runs it and
prints `live response verified` only after checking the reply.

| Service | Required environment variables | What the program reads |
| --- | --- | --- |
| PostgreSQL | `BLASTO_LIVE_POSTGRES_URL` | A connection URL for a test database. A constant query returns 42 without reading any tables. |
| Redis | `BLASTO_LIVE_REDIS_URL` | A test cache URL. The program checks whether `blasto:live:probe` exists and accepts 0 or 1. |
| Cloudflare R2 | `BLASTO_LIVE_R2_ACCOUNT_ID`, `BLASTO_LIVE_R2_BUCKET`, `BLASTO_LIVE_R2_ACCESS_KEY_ID`, `BLASTO_LIVE_R2_SECRET_ACCESS_KEY` | Put a text file named `blasto-live.txt` containing `blasto-ok` at the root of a test bucket first. The program reads it with a bucket read key. |
| Stripe | `BLASTO_LIVE_STRIPE_KEY`, `BLASTO_LIVE_STRIPE_CUSTOMER_ID` | Use an existing synthetic customer in the same sandbox. The test rejects keys without the `sk_test_` prefix before building and checks the returned customer ID and test mode. |
| GitHub | `BLASTO_LIVE_GITHUB_TOKEN` | A token with access to public profiles. The program checks the login for `octocat`. |
| Cloudflare API | `BLASTO_LIVE_CF_TOKEN` | A user API token. The program checks that the token is active. |

These calls only read data. They can count toward service quotas. Use isolated
test resources, the narrowest permissions available and short-lived credentials.
Keep secrets out of source files, shell history, public CI and shared logs.
The harness strips the sandbox variables from Blasto compiler commands, passes
only the selected settings to each native program and keeps service replies
out of test output. Clear your sandbox settings when finished.
