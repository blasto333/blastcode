# Check a sandbox connection

Run this from the repository root with a trusted checkout.

```sh
cargo test --test live_sandbox -- --nocapture
```

With no sandbox settings, each test runs `blasto check` and prints that it
skipped the live test. This checks every program without contacting any
service. Cargo may need to download build dependencies on the first run.

To try one service, supply its settings through a private local environment
and run the same command again. A missing setting skips the live call.
An empty setting fails the test. Stripe still requires a key that starts
with `sk_test_`. Slack requires a bot token that starts with `xoxb-`.
Twilio requires an account SID that starts with `AC`. SendGrid requires a
key that starts with `SG.`.
For each configured service that can read, the test builds a native program,
runs it and prints `live response verified` only after checking the reply.

A GitHub Actions workflow can run the same command on a schedule or by hand.
It unsets any empty secret first, so a missing secret skips that service and
the job stays green. The workflow does not run on pull requests.

| Service | Required environment variables | What the program reads |
| --- | --- | --- |
| PostgreSQL | `BLASTO_LIVE_POSTGRES_URL` | A connection URL for a test database. A constant query returns 42 without reading any tables. |
| Redis | `BLASTO_LIVE_REDIS_URL` | A test cache URL. The program checks whether `blasto:live:probe` exists and accepts 0 or 1. |
| Cloudflare R2 | `BLASTO_LIVE_R2_ACCOUNT_ID`, `BLASTO_LIVE_R2_BUCKET`, `BLASTO_LIVE_R2_ACCESS_KEY_ID`, `BLASTO_LIVE_R2_SECRET_ACCESS_KEY` | Put a text file named `blasto-live.txt` containing `blasto-ok` at the root of a test bucket first. The program reads it with a bucket read key. |
| Stripe | `BLASTO_LIVE_STRIPE_KEY`, `BLASTO_LIVE_STRIPE_CUSTOMER_ID` | Use an existing synthetic customer in the same sandbox. The test rejects keys without the `sk_test_` prefix before building and checks the returned customer ID and test mode. |
| GitHub | `BLASTO_LIVE_GITHUB_TOKEN` | A token with access to public profiles. The program checks the login for `octocat`. |
| Cloudflare API | `BLASTO_LIVE_CF_TOKEN` | A user API token. The program checks that the token is active. |
| AWS | `BLASTO_LIVE_AWS_ACCESS_KEY_ID`, `BLASTO_LIVE_AWS_SECRET_ACCESS_KEY`, `BLASTO_LIVE_AWS_REGION`, `BLASTO_LIVE_AWS_BUCKET`, `BLASTO_LIVE_AWS_KEY` | Put `blasto-ok` in that object first. The program reads it with `s3Get`. |
| S3 | `BLASTO_LIVE_S3_ACCESS_KEY_ID`, `BLASTO_LIVE_S3_SECRET_ACCESS_KEY`, `BLASTO_LIVE_S3_REGION`, `BLASTO_LIVE_S3_BUCKET`, `BLASTO_LIVE_S3_KEY` | The same file check through `blasto:s3`. |
| SQS | `BLASTO_LIVE_SQS_ACCESS_KEY_ID`, `BLASTO_LIVE_SQS_SECRET_ACCESS_KEY`, `BLASTO_LIVE_SQS_REGION`, `BLASTO_LIVE_SQS_QUEUE_URL` | Leave one message on a sandbox queue. `receive` hides that message until its timeout. |
| OpenAI | `BLASTO_LIVE_OPENAI_KEY` | Lists models. |
| Anthropic | `BLASTO_LIVE_ANTHROPIC_KEY` | The module can only send a message, so the test checks the program and skips the live write. |
| xAI | `BLASTO_LIVE_XAI_KEY` | Lists models. |
| Slack | `BLASTO_LIVE_SLACK_TOKEN` | Lists channels with a bot token. |
| Discord | `BLASTO_LIVE_DISCORD_TOKEN` | Reads the bot user. |
| Twilio | `BLASTO_LIVE_TWILIO_SID`, `BLASTO_LIVE_TWILIO_TOKEN` | Lists messages. |
| SendGrid | `BLASTO_LIVE_SENDGRID_KEY` | The module can only send mail, so the test checks the program and skips the live write. |
| Gmail | `BLASTO_LIVE_GMAIL_TOKEN` | Lists labels. |
| Google Drive | `BLASTO_LIVE_GDRIVE_TOKEN` | Lists files. |
| Google Docs | `BLASTO_LIVE_GDOCS_TOKEN`, `BLASTO_LIVE_GDOCS_ID` | Reads one test document. |
| Google Sheets | `BLASTO_LIVE_GSHEETS_TOKEN`, `BLASTO_LIVE_GSHEETS_ID` | Reads one test spreadsheet. |
| Google Calendar | `BLASTO_LIVE_GCALENDAR_TOKEN` | Lists events. |
| Google Contacts | `BLASTO_LIVE_GCONTACTS_TOKEN` | Lists contacts. |
| Dropbox | `BLASTO_LIVE_DROPBOX_TOKEN` | Lists the top folder. |
| Outlook | `BLASTO_LIVE_OUTLOOK_TOKEN` | Lists mail folders. |
| OneDrive | `BLASTO_LIVE_ONEDRIVE_TOKEN` | Lists files. |
| Microsoft Teams | `BLASTO_LIVE_TEAMS_TOKEN` | Lists joined teams. |
| Microsoft Calendar | `BLASTO_LIVE_MSCALENDAR_TOKEN` | Lists events. |
| ClickUp | `BLASTO_LIVE_CLICKUP_TOKEN`, `BLASTO_LIVE_CLICKUP_LIST_ID` | Lists tasks in one test list. |
| Calendly | `BLASTO_LIVE_CALENDLY_TOKEN` | Reads the signed-in user. |
| Coinbase | `BLASTO_LIVE_COINBASE_TOKEN` | Lists accounts. |
| X | `BLASTO_LIVE_X_TOKEN`, `BLASTO_LIVE_X_USER_ID` | Reads one user. |
| PagerDuty | `BLASTO_LIVE_PAGERDUTY_TOKEN` | The module can only change an alert, so the test checks the program and skips the live write. |
| Datadog | `BLASTO_LIVE_DATADOG_KEY` | The module can only send a metric, log or event, so the test checks the program and skips the live write. |
| MySQL | `BLASTO_LIVE_MYSQL_URL` | A constant query returns 1 without reading any tables. |
| SQL | `BLASTO_LIVE_SQL_URL` | A native SQL address in `DATABASE_URL`. Cloudflare D1 works only in a Worker, so this probe uses PostgreSQL, MySQL or SQLite. |

These calls only read data, except the write-only modules above and the SQS
receive. They can count toward service quotas. Use isolated test resources,
the narrowest permissions available and short-lived credentials.
Keep secrets out of source files, shell history, public CI and shared logs.
The harness strips the sandbox variables from Blasto compiler commands, passes
only the selected settings to each native program and keeps service replies
out of test output. Clear your sandbox settings when finished.
