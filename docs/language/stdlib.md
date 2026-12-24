# Standard library

**Source preview.** A Blasto program can work out the price of a meal by itself. To read today's menu from a file, a web service or a database, it needs help from outside. The standard library gives it that help in small modules.

These modules are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Import what you need

Put the import at the top of the file. Name each function you want.

```text
import { get, post } from "blasto:http";
```

The path starts with `blasto:`. The module comes with the compiler, so there is no package to install by hand. Each file imports the names it uses. Some modules share a name, such as `get`, `join`, `getSecret`, `apiGet` or `deleteFile`. In a source build, give one function a local name with `import { get as envGet } from "blasto:env";`. Now `envGet("PORT")` can read a setting while `get(token)` reads from `blasto:sync`. With an older compiler, put the imports in separate files.

Need something that is not in the list below? You can also [use a Rust crate or write a little Rust](rust-interop.md).

## Choose a module

| Module | What it does | Native programs and servers | Cloudflare Workers |
| --- | --- | --- | --- |
| [`blasto:http`](http.md) | Sends text, forms and files to web services and returns the reply. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:sql`](sql.md) | Reads and changes rows in a SQL database, alone or several at once. | `sqlx` with PostgreSQL, MySQL or SQLite | A Cloudflare D1 binding |
| [`blasto:postgres`](postgres.md) | Reads and changes rows in PostgreSQL. | `sqlx` | A REST gateway named by `POSTGRES_REST_URL` |
| [`blasto:mysql`](mysql.md) | Reads and changes rows in MySQL. | `sqlx` | A REST gateway named by `MYSQL_REST_URL` |
| [`blasto:mongodb`](mongodb.md) | Reads and changes documents in MongoDB. | `mongodb`, the official driver | A REST gateway named by `MONGODB_REST_URL` |
| [`blasto:redis`](redis.md) | Saves small pieces of text under a name and counts things. | `redis` | A Cloudflare Workers KV binding, without counting |
| [`blasto:memcached`](memcached.md) | Keeps text for a short time so you can reuse it. | `memcache` | Not supported |
| [`blasto:kafka`](kafka.md) | Sends and reads messages on a Kafka topic. | `rskafka` | A REST gateway named by `KAFKA_REST_URL` |
| [`blasto:rabbitmq`](rabbitmq.md) | Sends and reads messages on a RabbitMQ queue. | `lapin` | A REST gateway named by `RABBITMQ_REST_URL` |
| [`blasto:sqs`](sqs.md) | Sends, reads and deletes messages on Amazon SQS. | The official AWS SDK for Rust | Signed REST calls to `SQS_ENDPOINT_URL` |
| [`blasto:aws`](aws.md) | Saves files in S3, sends messages with SQS and reads secrets on AWS. | The official AWS SDK for Rust | Not supported |
| [`blasto:gcp`](gcp.md) | Saves files, sends messages and reads secrets on Google Cloud. | The official Google Cloud libraries for Rust | Not supported |
| [`blasto:azure`](azure.md) | Saves files, sends messages and reads secrets on Azure. | The official Azure SDK for Rust | Not supported |
| [`blasto:digitalocean`](digitalocean.md) | Saves files in Spaces and calls the DigitalOcean API. | `aws-sdk-s3` for Spaces and `reqwest` for the API | Not supported |
| [`blasto:cloudflare`](cloudflare.md) | Saves files in R2 and text in Workers KV, and calls the Cloudflare API. | `aws-sdk-s3` for R2 and `reqwest` for the rest | R2 and KV bindings, and Cloudflare's `fetch` |
| [`blasto:bunny`](bunny.md) | Saves files in Bunny Storage and clears old copies from its delivery network. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:dropbox`](dropbox.md) | Saves, reads and lists files in Dropbox. | `dropbox-sdk`, the official package, with `reqwest` | Cloudflare's `fetch` |
| [`blasto:gdrive`](gdrive.md) | Saves, reads and finds files in Google Drive. | `reqwest`, with Google's `google-cloud-auth` for the sign-in | Cloudflare's `fetch` |
| [`blasto:gmail`](gmail.md) | Reads the inbox, saves drafts and sends mail with Gmail. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:gdocs`](gdocs.md) | Creates a document and reads its text. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:gsheets`](gsheets.md) | Reads and writes spreadsheet cells. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:gslides`](gslides.md) | Creates a short slide deck. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:gcalendar`](gcalendar.md) | Lists bookings and adds a new one. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:gcontacts`](gcontacts.md) | Finds a person and saves a contact. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:outlook`](outlook.md) | Reads the inbox, saves drafts and sends mail with Outlook. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:onedrive`](onedrive.md) | Saves a file in OneDrive and reads it back. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:teams`](teams.md) | Lists teams and sends a channel message. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:mscalendar`](mscalendar.md) | Lists Outlook calendar events and adds a booking. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:imap`](imap.md) | Reads a mailbox, saves drafts and moves messages. | Rust's own `std::net` | Not supported |
| [`blasto:smtp`](smtp.md) | Sends a message, a reply or a forward. | Rust's own `std::net` | Not supported |
| [`blasto:fastmail`](fastmail.md) | Reads the inbox, saves drafts and sends mail with Fastmail. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:shopify`](shopify.md) | Lists products and reads an order. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:woocommerce`](woocommerce.md) | Lists products and reads an order. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:square`](square.md) | Lists payments and customers. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:paypal`](paypal.md) | Creates an order and reads its status. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:amazon`](amazon.md) | Lists marketplace orders and catalog items. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:x`](x.md) | Searches posts and publishes a short update. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:meta`](meta.md) | Reads a Page feed and publishes a post. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:linkedin`](linkedin.md) | Reads a profile and publishes a short post. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:youtube`](youtube.md) | Searches videos and reads uploads. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:tiktok`](tiktok.md) | Lists a creator's videos. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:reddit`](reddit.md) | Reads a subreddit and submits a post. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:airtable`](airtable.md) | Lists and updates rows in a base. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:asana`](asana.md) | Lists tasks and marks one done. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:jira`](jira.md) | Searches issues and adds a comment. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:clickup`](clickup.md) | Lists tasks and creates a new one. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:trello`](trello.md) | Lists boards and adds a card. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:calendly`](calendly.md) | Lists scheduled events and the people who booked them. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:docusign`](docusign.md) | Creates an envelope and checks whether it is signed. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:supabase`](supabase.md) | Reads and changes tables through the Supabase REST API. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:firebase`](firebase.md) | Reads and changes documents in Firebase Realtime Database. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:auth0`](auth0.md) | Reads and creates Auth0 users. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:clerk`](clerk.md) | Reads and creates Clerk users. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:s3`](s3.md) | Saves, reads and deletes files in Amazon S3. | The official AWS SDK for Rust | Signed REST calls to `S3_ENDPOINT_URL` |
| [`blasto:r2`](r2.md) | Saves, reads and deletes files in Cloudflare R2. | `aws-sdk-s3` | An R2 binding, or signed REST calls |
| [`blasto:datadog`](datadog.md) | Sends metrics, logs and events to Datadog. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:sentry`](sentry.md) | Sends errors and events to Sentry. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:pagerduty`](pagerduty.md) | Opens, acknowledges and resolves PagerDuty incidents. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:appstore`](sdks.md) and the other [web service modules](sdks.md) | Calls Apple, finance, support, shipping, media, maps and weather APIs. | `reqwest` through `blasto:http` | Cloudflare's `fetch` |
| [`blasto:stripe`](services.md) and the other [service modules](services.md#choose-a-module) | Calls Stripe, Slack, Twilio, email, chat, AI and CRM services. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:fs`](core-modules.md#files-and-folders) | Reads and saves files. | Rust's own `std::fs` | Not supported |
| [`blasto:path`](core-modules.md#file-paths) | Works with the names of files and folders. | Rust's own `std::path` | JavaScript with the same rules |
| [`blasto:env`](core-modules.md#settings-from-the-environment) | Reads settings from outside the program. | Rust's own `std::env` | Variables and secrets of the Worker |
| [`blasto:time`](core-modules.md#dates-and-time) | Tells the time and writes dates. | `chrono` | `Date` |
| [`blasto:json`](core-modules.md#json-text) | Finds a value in JSON and tidies the text. | `serde_json` | `JSON` |
| [`blasto:regex`](core-modules.md#search-with-a-pattern) | Finds and replaces text with a pattern. | `regex` | `RegExp` |
| [`blasto:url`](core-modules.md#web-addresses) | Takes a web address apart or builds one. | `url` | `URL` |
| [`blasto:compress`](core-modules.md#make-text-smaller) | Makes long text smaller. | `flate2` and `base64` | `CompressionStream` and `DecompressionStream` |
| [`blasto:process`](core-modules.md#other-programs) | Reads arguments, runs another program and sets the exit code. | Rust's own `std::process` | Not supported |
| [`blasto:sync`](core-modules.md#shared-values) | Keeps values that every part of a running program can use. | Rust's own `std::sync` | Not supported |
| [`blasto:csv`](core-modules.md#spreadsheets) | Reads and writes rows for a spreadsheet. | Blasto's own code | The same code |
| [`blasto:yaml`](core-modules.md#settings-in-yaml) | Reads and writes YAML files. | Blasto's own code | The same code |
| [`blasto:toml`](core-modules.md#settings-in-toml) | Reads and writes TOML files. | Blasto's own code | The same code |
| [`blasto:crypto`](crypto.md) | Locks private text, protects passwords, signs messages and makes random values. | `aes-gcm`, `argon2`, `hmac` and `sha2` | Cloudflare's Web Crypto, without password hashing |

The native column names the main Rust package each module uses. `blasto:fs`, `blasto:path`, `blasto:env`, `blasto:process` and `blasto:sync` need no package, since Rust already includes that code. `blasto:csv`, `blasto:yaml` and `blasto:toml` need none either. The two database modules also use `tokio` and `serde_json`, and `blasto:sql` uses `base64` too. The five cloud modules also use `tokio`. The three modules for online files also use `serde_json`, and `blasto:gdrive` uses `tokio` too. `blasto:redis`, `blasto:gcp`, `blasto:azure` and `blasto:gdrive` also use `rustls` for secure connections. Spaces and R2 accept the same requests as Amazon S3, so those modules use the S3 package from AWS. `blasto:crypto` also uses `rand`, `uuid`, `base64` and `hex`. An unknown name stops the check and lists the choices.

```text
unknown standard library module `blasto:web`. Choose from `blasto:http`, `blasto:sql`, `blasto:postgres`, `blasto:mysql`, `blasto:mongodb`, `blasto:redis`, `blasto:memcached`, `blasto:kafka`, `blasto:rabbitmq`, `blasto:sqs`, `blasto:aws`, `blasto:gcp`, `blasto:azure`, `blasto:digitalocean`, `blasto:cloudflare`, `blasto:bunny`, `blasto:dropbox`, `blasto:gdrive`, `blasto:gmail`, `blasto:gdocs`, `blasto:gsheets`, `blasto:gslides`, `blasto:gcalendar`, `blasto:gcontacts`, `blasto:outlook`, `blasto:onedrive`, `blasto:teams`, `blasto:mscalendar`, `blasto:imap`, `blasto:smtp`, `blasto:fastmail`, `blasto:shopify`, `blasto:woocommerce`, `blasto:square`, `blasto:paypal`, `blasto:amazon`, `blasto:x`, `blasto:meta`, `blasto:linkedin`, `blasto:youtube`, `blasto:tiktok`, `blasto:reddit`, `blasto:airtable`, `blasto:asana`, `blasto:jira`, `blasto:clickup`, `blasto:trello`, `blasto:calendly`, `blasto:docusign`, `blasto:supabase`, `blasto:firebase`, `blasto:auth0`, `blasto:clerk`, `blasto:s3`, `blasto:r2`, `blasto:datadog`, `blasto:sentry`, `blasto:pagerduty`, `blasto:appstore`, `blasto:apns`, `blasto:applepay`, `blasto:cloudkit`, `blasto:quickbooks`, `blasto:xero`, `blasto:plaid`, `blasto:coinbase`, `blasto:zendesk`, `blasto:intercom`, `blasto:freshdesk`, `blasto:shippo`, `blasto:easypost`, `blasto:ups`, `blasto:fedex`, `blasto:usps`, `blasto:mux`, `blasto:cloudinary`, `blasto:elevenlabs`, `blasto:spotify`, `blasto:figma`, `blasto:gmaps`, `blasto:mapbox`, `blasto:openweather`, `blasto:stripe`, `blasto:slack`, `blasto:twilio`, `blasto:sendgrid`, `blasto:resend`, `blasto:discord`, `blasto:openai`, `blasto:anthropic`, `blasto:xai`, `blasto:github`, `blasto:linear`, `blasto:notion`, `blasto:hubspot`, `blasto:salesforce`, `blasto:fs`, `blasto:path`, `blasto:env`, `blasto:time`, `blasto:json`, `blasto:regex`, `blasto:url`, `blasto:compress`, `blasto:process`, `blasto:sync`, `blasto:crypto`, `blasto:csv`, `blasto:yaml`, `blasto:toml`
```

## Handle a failure

A call can fail. The service may be down, or a file may be missing. Every module gives you the same three choices.

- **Stop.** Use the call by itself. If it fails, the program stops and prints the reason and the line.
- **Use a backup.** Write `get(url) ?? "closed"` to use other text when the call fails.
- **Decide.** Write `if (const page = get(url)) { ... } else (const reason) { ... }`. The first block gets the reply. The second gets the reason as text.

## Keep secrets out of the code

Never write a password or key in a `.blasto` file. Save it in an environment variable. That is a named value your computer or host keeps for the program. Give Blasto only the name.

```text
get(url, { bearerEnv: "MENU_TOKEN" })
```

A database or cache address works the same way, since it often holds a password. Each module reads its own variable unless you name another one.

| Module | Variable |
| --- | --- |
| `blasto:sql` | `DATABASE_URL` |
| `blasto:postgres` | `POSTGRES_URL` |
| `blasto:mysql` | `MYSQL_URL` |
| `blasto:mongodb` | `MONGODB_URI` |
| `blasto:redis` | `REDIS_URL` |
| `blasto:memcached` | `MEMCACHED_URL` |
| `blasto:kafka` | `KAFKA_BROKERS` |
| `blasto:rabbitmq` | `RABBITMQ_URL` |
| `blasto:supabase` | `SUPABASE_URL` and `SUPABASE_KEY` |
| `blasto:firebase` | `FIREBASE_URL` and `FIREBASE_TOKEN` |
| `blasto:auth0` | `AUTH0_DOMAIN` and `AUTH0_TOKEN` |
| `blasto:clerk` | `CLERK_API_URL` and `CLERK_SECRET_KEY` |
| `blasto:datadog` | `DATADOG_URL` and `DATADOG_API_KEY` |
| `blasto:sentry` | `SENTRY_URL` and `SENTRY_TOKEN` |
| `blasto:pagerduty` | `PAGERDUTY_URL` and `PAGERDUTY_TOKEN` |
| `blasto:bunny` | `BUNNY_STORAGE_KEY`, `BUNNY_STORAGE_ZONE`, `BUNNY_STORAGE_REGION` and `BUNNY_API_KEY` |
| `blasto:dropbox` | `DROPBOX_ACCESS_TOKEN` |
| `blasto:gdrive` | `GOOGLE_DRIVE_ACCESS_TOKEN` |
| `blasto:gmail` | `GMAIL_ACCESS_TOKEN` |
| `blasto:outlook` | `OUTLOOK_ACCESS_TOKEN` |
| `blasto:fastmail` | `FASTMAIL_ACCESS_TOKEN` |
| `blasto:imap` | `IMAP_URL`, `IMAP_USER` and `IMAP_PASSWORD` |
| `blasto:smtp` | `SMTP_URL`, `SMTP_USER` and `SMTP_PASSWORD` |
| `blasto:shopify` | `SHOPIFY_ACCESS_TOKEN` and `SHOPIFY_STORE_URL` |
| [Web service modules](sdks.md) | A token or key such as `OPENWEATHER_KEY`, plus a `*_BASE_URL` for a mock server |
| `blasto:stripe` | `STRIPE_SECRET_KEY` |
| `blasto:slack` | `SLACK_BOT_TOKEN` |
| `blasto:twilio` | `TWILIO_AUTH_TOKEN` and `TWILIO_ACCOUNT_SID` |
| `blasto:sendgrid` | `SENDGRID_API_KEY` |
| `blasto:resend` | `RESEND_API_KEY` |
| `blasto:discord` | `DISCORD_BOT_TOKEN` |
| `blasto:openai` | `OPENAI_API_KEY` |
| `blasto:anthropic` | `ANTHROPIC_API_KEY` |
| `blasto:xai` | `XAI_API_KEY` |
| `blasto:github` | `GITHUB_TOKEN` |
| `blasto:linear` | `LINEAR_API_KEY` |
| `blasto:notion` | `NOTION_TOKEN` |
| `blasto:hubspot` | `HUBSPOT_ACCESS_TOKEN` |
| `blasto:salesforce` | `SALESFORCE_ACCESS_TOKEN` and `SALESFORCE_INSTANCE_URL` |

The cloud modules sign in with fixed variables or with a sign-in that your computer or host already has. No option accepts a key. See [AWS](aws.md#sign-in-without-a-key-in-the-code), [Google Cloud](gcp.md#sign-in-without-a-key-in-the-code), [Azure](azure.md#sign-in-without-a-key-in-the-code), [DigitalOcean](digitalocean.md#keep-keys-out-of-the-code) and [Cloudflare](cloudflare.md#use-it-in-a-native-program). A native program can also use a Google sign-in for [Google Drive](gdrive.md#sign-in-without-a-key-in-the-code).

`blasto:crypto` has no variable of its own. Name one in `keyEnv` each time you use a key.

The program reads the value of `MENU_TOKEN` when it runs. The compiler rejects text that does not look like a variable name. The error does not repeat what you typed. This check cannot spot every secret, so review your code before you share it.

## Where modules work

| Build | `blasto:http`, `blasto:sql`, `blasto:postgres`, `blasto:mysql`, `blasto:mongodb`, `blasto:redis`, `blasto:kafka`, `blasto:rabbitmq`, `blasto:sqs`, `blasto:crypto`, `blasto:cloudflare`, `blasto:bunny`, `blasto:dropbox`, `blasto:gdrive`, `blasto:supabase`, `blasto:firebase`, `blasto:auth0`, `blasto:clerk`, `blasto:s3`, `blasto:r2`, `blasto:datadog`, `blasto:sentry`, `blasto:pagerduty`, the [web service modules](sdks.md), the mail, shop, social and office REST modules, the [service modules](services.md), `blasto:path`, `blasto:env`, `blasto:time`, `blasto:json`, `blasto:regex`, `blasto:url` and `blasto:compress` | `blasto:memcached`, `blasto:aws`, `blasto:gcp`, `blasto:azure`, `blasto:digitalocean`, `blasto:imap`, `blasto:smtp`, `blasto:fs`, `blasto:process` and `blasto:sync` |
| --- | --- | --- |
| `run`, `build` and `build --emit=rust` | Yes | Yes |
| `serve` and `build --emit=server` | Yes | Yes, except [`exit`](core-modules.md#in-a-server) |
| `build --emit=worker` | Yes. SQL calls use D1, Redis calls use Workers KV and Cloudflare calls use bindings. Crypto calls use Web Crypto. Database, queue, S3 and R2 calls use REST or a binding. | No |
| `check` and `doc` | Yes | Yes |
| `test` | Offline | Offline |
| `build --target` for Windows, macOS or Linux (source preview) | Yes, with the target toolchain and libraries | Yes |
| `--emit=browser`, `--emit=cgi`, `--emit=asm` and other `--target` builds | No | No |

For a [classic CGI form](web.md#use-cgi-on-shared-hosting), call `formField(name: string): string` from `blasto:cgi` without any `@GET` routes. This allows `blasto:env` and `blasto:fs` in the same CGI build. The table describes CGI builds with routes.

Where the table says no, the compiler stops and points to the call. `check` and `doc` never send a request, open a file or start a program. In `test`, calls fail with a reason such as `the network is off in tests` or `files are off in tests`. For `blasto:crypto` the reason is `crypto calls are off in tests`. The exceptions are `blasto:path`, `blasto:csv`, `blasto:yaml` and `blasto:toml`, and `encode` and `decode` from `blasto:url`. They only work with text you give them, so they run in tests too.

`blasto:csv`, `blasto:yaml` and `blasto:toml` are missing from the table because they work in every build, including the ones in the last row.

Tests stay offline so they give the same answer each time. Use a backup or an `else` block to test what your program does when a service is down.

## Before the first build

A native program that calls a module with a Rust package uses [Cargo](https://doc.rust-lang.org/cargo/), Rust's build tool. Cargo downloads the Rust packages that the module needs. The first build needs a network connection and can take a few minutes.

- Build once with `build`, then start the finished program. `run` builds again each time.
- Cargo picks the newest matching versions of these packages. Two builds on different days can use different versions.
- The AWS, Google, Azure and Dropbox packages stay at fixed versions that work with Rust 1.88. The packages they depend on can still change. Memcached keeps a pool package at a version that still builds with Rust 1.88.
- The offline SDK cannot download packages, so it cannot build native programs that need them. It can still build a Worker.
- A program that calls no module builds as before and downloads nothing. The same is true if it calls only `blasto:fs`, `blasto:path`, `blasto:env`, `blasto:process`, `blasto:sync`, `blasto:csv`, `blasto:yaml` and `blasto:toml`. Those programs also build with the offline SDK.

## Add a module

This part is for people who work on the compiler. Each module is one table in `src/stdlib/`. It lists the functions, their inputs, the options and the code for each kind of build. Copy the shape of `src/stdlib/http.rs`, of `src/stdlib/path.rs` for a module without options or packages, or of `src/stdlib/csv.rs` for one that only works with text. Then add the table to `MODULES` in `src/stdlib/mod.rs`. Imports, error messages, target checks, Cargo files and Workers read that list.

A module for one web service can start as an ordinary `.blasto` file. Import `requestJson`, `postForm`, `postMultipart` or `requestFull` from [`blasto:http`](http.md#function-reference). They already handle keys, retries, time limits and idempotency keys on every kind of build.

Test a module against a real local server. `cargo test --locked --offline --test stdlib_mock_server` starts one on `127.0.0.1` and runs compiled programs against it. `cargo test --locked --offline --test stdlib_rest` does the same for the service modules, `cargo test --locked --offline --test stdlib_sdks_mock` does the same for the web service modules, and `cargo test --locked --offline --test stdlib_third_party` covers the remaining REST modules. Those tests use a small stand-in for the `reqwest` package, since Cargo cannot download anything offline. Add `-- --ignored` to the mock server test to build with the real packages, which also covers SQLite and AWS. `cargo test --locked --offline --test stdlib_sdk_mock -- --ignored` builds the Google Cloud, Azure, DigitalOcean, Bunny, Dropbox, Drive and Memcached modules with their real packages and talks to a local server. A native program can point those modules at a server on this computer with a local `http://127.0.0.1` address. Production still uses the usual HTTPS addresses. `node tests/stdlib_worker.mjs target/release/blasto` and `node tests/stdlib_rest_worker.mjs target/release/blasto` do the same for a Worker. They need Node 22.13 or newer and the `wasm32-wasip1` target.
