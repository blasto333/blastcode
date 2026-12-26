# Blasto development review

The website source left this repository. Specs that remain here live under `spec/website/`. Public pages are on https://blasto.dev/. Older notes below may still mention `website/` paths from before the move. Clickable links that pointed at removed files now use the remaining spec paths, a public page, or plain text.

## Editor lookups, coverage settings and review tests

Daily review of the project map, editor symbols, arithmetic fix hook and BlastoSpec coverage. Hover and go to definition now use the full namespaced name, so `cart.total` and `cart.tax` stay distinct. If that full name is not a helper, the editor still looks up the name under the cursor, so `Light` in `Light.Red` finds the enum. A half-written declaration such as `function (` no longer hides the functions below it. The editor can also open a function imported from a `pkg:` package. A broken `blastospec.enforcement.json` or an invalid `BLASTOSPEC_*` override now fails the coverage check instead of dropping a required check back to warn. New tests cover those cases and the remaining arithmetic crash reasons. See [BlastoSpec enforcement](docs/blastospec-enforcement.md) and the [CLI guide](docs/language/cli.md). This checkout has no website folder. No package was published.

## Required BlastoSpec coverage

`coverage_check` and `require_spec` are now `required`, so a gap fails the GitHub, Bitbucket and Origin builds. The scan also reads `.blasto` files for `@GET` routes, path comparisons, match arms, prefixes, help text and screens. It found two routes missing from the spec, `GET /` and `GET /total`, in the starters that `blasto new --template` creates. [language.blastospec](spec/language.blastospec) revision 12 lists them for owner review. Programs under `examples` and `tests` are still skipped. See [BlastoSpec enforcement](docs/blastospec-enforcement.md). No compiler, website or package change.

## Package loading fixes and import tests

Daily review of module loading and pkg: packages. A pinned package now restores its recorded commit even after its branch or tag is deleted. A changed cache copy is checked against a fresh checkout before it is pinned. Only a top-level or [package] entry in blasto.toml selects the package entry. Package git commands ignore repository variables set by git hooks and use their own index, and checkouts keep committed line endings. A warm cache no longer resolves a branch deleted upstream. Programs without package imports no longer fail on an invalid blasto.lock or cache setting. An entry named main.blasto inside src finds the project lockfile. An empty or relative XDG_CACHE_HOME is ignored. A wildcard import from a blasto: module now says only rust: accepts it. New tests cover these fixes and add coverage for import limits, diagnostics, lockfiles, package limits, subpaths and links. Full cargo test and BlastoSpec coverage passed locally.

## Unified Windows and Mac certificate signing

Windows signing still uses Azure Artifact Signing with GitHub OIDC, SHA256 digests and the Microsoft timestamp service. `AZURE_SIGNER_NAME` is optional: if it is set, the publisher must match; if it is unset, the signed file must show a non-empty publisher. Every signed EXE and MSI is checked with `Get-AuthenticodeSignature`. Mac signing reads only `MACOS_CERTIFICATE_P12`, `MACOS_CERTIFICATE_PASSWORD` and `APPLE_API_KEY_P8`, plus `APPLE_API_KEY_ID`, `APPLE_API_ISSUER_ID` and `APPLE_TEAM_ID`. The older Apple certificate secret names are gone. The Mac job signs with the hardened runtime, notarizes with `notarytool` and verifies with `codesign --verify --deep --strict`. A bare compiler uses an online notarization check. An `.app`, `.dmg` or `.pkg` would be stapled and assessed with Gatekeeper. Linux GPG signing is unchanged. The `blasto-windows-signing`, `blasto-mac-signing` and `blasto-linux-signing` environments stay in place. Release tags and release builds fail closed and name any missing setting. Pull request and CI builds stay unsigned. See the [signing guide](docs/CODE_SIGNING.md). Nothing was published.

## Standard release signing names and fail-closed publishes

Windows signing still uses Azure Artifact Signing and the existing `AZURE_*` settings. Mac signing now reads `MACOS_CERTIFICATE_P12` and `MACOS_CERTIFICATE_PASSWORD`, with a fallback to the older `APPLE_CERTIFICATE_*` names. Linux signing writes a `.asc` file for the archive, the extracted compiler, and `SHA256SUMS`, then publishes `blasto-release-key.asc` and checks every signature against `LINUX_GPG_FINGERPRINT`. Publishing GitHub or npm files now requires signing. A missing credential stops the run. Pull request builds still pass without signing secrets. See the [signing guide](docs/CODE_SIGNING.md). Nothing was published.

## Blasto 0.8.0 presentation and project links

The README, goals and plan describe Vibe as available by invitation. The README and goals link to Blasto OS, which is in development with no release date set. The repository had only the PDF, so the rebuilt 21-slide deck uses the tour example throughout. All three bookings returned the expected counts on native and WASI with the 0.8.0 source build. Both saved tour reports matched the spec. These checks ran directly because the sandbox blocked the Node test runner. The edited files and extracted slide text contain no em dashes. No website or package was published.

## Third-party mock servers and sandbox probes

The remaining REST modules now compile and run against a local mock server in `tests/stdlib_third_party.rs`. The Google Cloud, Azure, DigitalOcean, Bunny, Dropbox, Drive and Memcached modules build with their real packages in `tests/stdlib_sdk_mock.rs` and talk to a local server. A native program can point those modules at `http://127.0.0.1`. Local Google Cloud calls send `Authorization: Bearer local-token`. Production still uses the usual HTTPS addresses. The [sandbox guide](docs/live-sandbox-testing.md) adds read-only live probes. A missing setting skips that service. An empty setting fails. Write-only modules are checked and skip the live write. The live workflow runs by hand or once a night and stays green when only some secrets are set. This checkout has no `website/` directory. No live site or package was published.

## Windows desktop test timeout

The Windows `desktop` test failed with socket error 10060 because the first `/api/metrics` request waited on PowerShell `Get-CimInstance` for uptime. Passing Windows runs spent about 4 seconds in that first server session, and the test only waits 5 seconds for a reply. Linux and macOS finished the same session in under 100 ms. The desktop app now reads uptime with `sysinfo`, accepts `--port 0`, and prints the bound address. The offline test waits for that line instead of opening a silent TCP probe. This checkout has no website folder. No live site or package was published.

## Public docs cleanup

Dead `https://blasto.dev/docs/` links now point at the live [language guide](https://blasto.dev/blasto/guide/). Coding-agent pages use [llms.txt](https://blasto.dev/llms.txt) or [guide.md](https://blasto.dev/blasto/guide.md). The extra `llms-*.txt` files on blasto.dev return 404. Install notes name 0.7.0 after checking GitHub, npm, crates.io, Docker and Homebrew. WinGet still does not list Blasto, so Windows installs keep the signed MSI. Public pages no longer name private repositories or internal Node setup. Frozen study files under `benchmarks/open-model/` were left unchanged. No live site or package was published.

## External package imports

A source build can import a reusable `.blasto` library with `pkg:owner/repo@v1`. `blasto:` stays reserved for compiler modules, and `rust:` stays reserved for crates. The compiler checks every part of a `pkg:` path before it touches a cache folder, git or a URL. It pins the commit and a content hash in `blasto.lock`. A later fetch uses `FETCH_HEAD`, so a cached branch follows the new commit. Cache checkouts use a unique staging folder. The offline SDK loads a complete cached package and refuses to restore a missing checkout. The editor keeps unsaved local files and can follow a `pkg:` import from a local dependency. Those editor tests use the same encoded `file:` URIs on Windows and Linux. When a local file is read from disk, the editor canonicalizes the entry folder first so Windows `\\?\` paths still load. `blasto.toml` accepts quoted entry names and inline comments. Later builds can reuse the cache offline. The same package source is compiled for native programs and Cloudflare Workers. `cargo test` checks the Worker program and builds the Worker when `wasm32-wasip1` is already installed. Linux CI builds that Worker after it adds the target. Tests use a local git mirror and do not call GitHub. This checkout has no `website/` directory. No live site or package was published.

## Instructions after the website move

The website source left this repository in PR #277. `AGENTS.md`, `CLAUDE.md` and the pull request template still told contributors to edit `website/home.blasto` and run `node website/build-docs.mjs`. They now point to the website repository and to `python3 scripts/generate-docs.py`, which builds `docs/generated/`. `ai/job_016.mjs` reads the growth build spec from `spec/website/` again and passes. The tour comparison in the [assistant guide](ai/README.md#which-tour-build-missed-a-seat) copies the `.blastospec` reports the checker expects. The [Homebrew guide](packaging/homebrew/README.md) names 0.7.0, the version the formula pins.

The Cargo, npm, Windows and SDK guides now name 0.7.0 after checking GitHub, npm, crates.io, Docker and Homebrew. WinGet still does not list Blasto, so Windows installs keep the signed MSI. Older notes here and in `docs/handoffs/` may still mention `website/` paths from before the site moved. Specs that remain in this repository now live under `spec/website/`. Public pages are on https://blasto.dev/. Nothing was published.

## Complete CLI and library reference dumps

`blasto doc --cli --json` and the `commands` list in `blasto doc --reference --json` now export every help command, including spec, d1, map, serve, repair tools, `--licenses`, `--help` and `--version`. Each command keeps `command` and `summary` and adds `category`, `flags` and runnable `examples`. Stdlib modules, builtins and error codes include a non-empty summary or description and an example. Unit and catalog tests fail if a help command, stdlib function or example is missing. This checkout has no `website/` directory. Generated docs are rebuilt from the compiler. No live site or package was published.

## Starter projects and local playground

Based on `889bb2b`. The six starters ship inside the CLI. Plain `new` still writes Hello and refuses an existing directory. The Worker uses a fresh build directory. The CGI starter prints an HTML response as a native executable and returns HTML inside JSON through the route adapter.

The Node playground runs trusted code on loopback with the user's permissions. Temporary directories and time and size limits do not isolate programs from files, credentials or the network. The browser streams output as it arrives. API clients receive one JSON result by default.

- Clippy passed with warnings denied. All 116 CLI, two catalog and two starter integration tests passed. Every starter passed check and test outside the checkout. Cargo listed all seven embedded files for packaging.
- Checked both cafe routes, built the Worker and CGI adapter, ran the HTML executable and verified the scheduled log with and without a configured task. Chromium ran all three commands for five presets at widths of 390 and 1360 pixels. A timed process stopped at the ten-second limit and its directory was removed.
- Generated docs and checked freshness. BlastoSpec coverage passed locally with sibling comparisons skipped. The extension is in PR #335. This checkout has no website directory. No live deployment, package publication or remote review.

## Compiler hardening and sandbox checks

The seeded [compiler suite](tests/compiler_fuzz.rs) checks 1,000 distinct mutations of five examples, the five originals, 24 integer boundaries and 31 malformed or deeply nested inputs. Each runs through `check --json` in a separate process. No input caused a compiler panic, stack overflow or internal error. [Diagnostic tests](tests/error_messages.rs) check source positions and local hints for imports, function signatures, calls, templates, punctuation and unsupported targets.

All 129 tests in the CLI, documentation catalog, compiler fuzz, error message and sandbox suites passed. The syntax suite passed 41 native and WASI programs and 88 expected rejections. Generated docs were current. BlastoSpec coverage passed in warning mode with sibling repositories unavailable.

The [sandbox guide](docs/live-sandbox-testing.md) explains how to verify six read-only calls. All programs passed offline checks. A synthetic non-test Stripe key was rejected. Live responses still need verification with sandbox credentials. Nothing was published.

The Windows debug build overflowed its 1 MiB main-thread stack on 4,096 nested parentheses, so `malformed_and_deep_inputs` failed there. The CLI now runs on a thread with a 16 MiB stack. With a 512 KiB main stack on Linux, the debug CLI reports `expression too complex` for that input. The compiler fuzz, error message, sandbox and CLI unit tests passed.

## Phase 1C native apps

[blastokit](examples/apps/devtools-cli/) searches files, converts data and saves links. [Blasto Desktop](examples/apps/desktop-app/) shows local system details and stores notes in the working folder. The dashboard uses a loopback server and the system browser. A single server serializes note edits and replaces the saved file only after writing a new copy.

- Started at `b87a827`. Checked the project handoffs and open heads #328, #329 and #330. The format imports use the standard library alias patch and tests from #330 (`ba9f27b`). Typed guards now check the result of a module call, including bytes and booleans. A constant true loop emits Rust `loop` and keeps the iteration budget.
- `readBytes` and `sha256Bytes` handle binary files up to 1 MiB. A zero byte and an invalid UTF-8 byte gave the same SHA-256 result in the native app and the Worker host function.
- Desktop targets now reach Cargo for Rust crates and native modules. The compiler looks for the executable in the target's folder with its platform suffix. Native Linux and explicit Linux builds ran here. The Windows and macOS paths have compiler tests. Running on those systems and opening the bundle in Finder remain to be checked.
- The [offline tests](tests/example_apps_phase1c.rs) passed with cached crates. CI fetches those crates before testing. The Linux browser checks passed at widths of 360 and 1200 pixels. The macOS launcher script used a temporary home and a simulated browser opener on Linux.
- Compiler unit tests, core modules, crypto, formats, Rust interop, formatting and focused Clippy passed. Syntax passed for 41 programs on native and WASI and 88 rejected inputs. Regenerated and checked the docs. The coverage script passed with no sibling repositories supplied. The separate operation checker cannot read the v5 language service spec, which already exceeded its 64 KiB limit. All-target Clippy on the installed toolchain flagged existing parallel, HTTP, compression and SQL code.
- Reviewed the goals, plan, examples and packaging guides. The apps require a source checkout. This checkout has no website folder. No website, package or release was published.

## Phase 1A web apps

Reviewed the handoffs at 4048ebd and checked the file lists of open PRs 326 and 327 for handoff changes. The [Worker](examples/apps/cloudflare-worker-api/) makes dated cafe labels. Local Wrangler returned HTTP 500 until the shared WASI host supplied the clock import required by the generated module. The [guestbook](examples/apps/cgi-guestbook/) uses a new native `blasto:cgi` form reader. A route-free CGI program that calls it can use environment variables and files and print its own HTML. Existing JSON routes keep their GET and body checks.

[Integration tests](tests/example_apps_phase1a.rs) check both programs, run their inline tests, build both hosts, decode a label and exercise escaped, persistent and rejected submissions. Worker doctor, local Wrangler and its deploy dry run, Python CGI, the native and WASI syntax suite, server and CGI tests, compiler and catalog tests, generated reference and local BlastoSpec checks passed. The coverage script skipped the sibling repository check. This checkout lacks the website directory. Apache, nginx and lighttpd setup remains untested. Use a small trusted guestbook until writes are serialized and abuse controls are in place. No deployment or publication.
## Editor preview

Based on main at `889bb2b`. Checked the Blasto, Spec and AI handoffs and open PR heads. The [VS Code and Cursor extension](editors/vscode/) starts `blasto lsp` over stdio. It sends full documents. The server checks buffers with the project map frontend and strict spec reader, uses UTF-16 positions and reads all 110 modules from the compiler catalog. It never runs the program. A small scanner handles navigation while code is incomplete and catches simple literal type mismatches. Use `blasto check` for type errors that require Rust. Spec syntax errors point to the JSON error location. Schema errors appear at the start of the document.

- All 116 CLI, two catalog and two stdio tests passed. A separate JSON-RPC client checked the market example’s on-disk definition and valid, incomplete and duplicate-key specs.
- The debug CLI passed 41 native and WASI programs and 88 expected rejections with Node 22. Documentation regeneration and the bundle check passed. BlastoSpec coverage passed in warning mode with sibling checks skipped.
- All six extension JSON files and JavaScript syntax passed. Packaged and checked the VSIX archive. A desktop editor smoke test remains. The website directory was absent. No publication or deployment.

## Local chat and weather apps

Built from `b87a827`. [Common Room](examples/apps/realtime-chat/) polls every 1.5 seconds and saves 50 messages per room. [Weather desk](examples/apps/weather-app/) shares one ten-minute cache between the terminal and dashboard. Both use Rust interop for loopback HTTP because the built-in server accepts GET and returns JSON only. Run these examples with trusted local users. Chat tokens expire on restart and display names are public.

Chat imports `get` from both `blasto:sync` and `blasto:env`. The parser now accepts `get as envGet` for a standard library function. It checks the original name against the catalog and checks the local name for collisions. Local files and named Rust imports keep their existing rules.

- All 19 inline tests and both `example_apps_phase1b` tests passed with Cargo offline after fetching dependencies. The native CI job fetches the app crates before testing. The tests use temporary directories, loopback servers and sample or cached weather.
- Chromium checks passed for two chat tabs, room switching and weather unit changes on phone and desktop layouts. Live Open-Meteo lookups and cache reuse worked.
- Module, core library, crypto and HTTP suites passed. Syntax checks passed for 41 native and WASI programs and 88 rejected inputs. Regenerating the documentation bundle produced no changes.
- BlastoSpec coverage passed without sibling repositories. The separate `spec check` command rejects the language reference because it already exceeded 64 KiB on the base branch. The website directory is absent from this checkout. No deployment or release.

## Mail, shops and office modules

The source preview adds REST modules for Gmail, Google Docs, Sheets, Slides, Calendar and Contacts, Outlook, OneDrive, Teams, Microsoft Calendar, Fastmail, Shopify, WooCommerce, Square, PayPal, Amazon, X, Meta, LinkedIn, YouTube, TikTok, Reddit, Airtable, Asana, Jira, ClickUp, Trello, Calendly and DocuSign. Native programs and Workers send the same HTTPS calls. `urlEnv` can point at `http://127.0.0.1` for tests.

`blasto:gmail`, `blasto:outlook` and `blasto:fastmail` cover inbox search, full messages, attachments, drafts, send, labels, read state, archive, trash and delete. `blasto:imap` does those mailbox jobs on a native server. `blasto:smtp` sends a message, a reply or a forward, including attachments. IMAP and SMTP stay native. Tokens stay in environment variables. `blasto doc --stdlib` lists these modules with the rest of the library. See the [standard library](docs/language/stdlib.md) and [language.blastospec](spec/language.blastospec). Nothing was published.

## Hybrid SDK modules

The source preview adds REST modules for Apple, finance, support, shipping, media, maps and weather. Each module sends its calls through [`blasto:http`](docs/language/http.md), so a native program and a Cloudflare Worker share one client. Keys stay in environment variables. A `*_BASE_URL` variable can point a module at a mock server. See [web service modules](docs/language/sdks.md).

- Importing one of these modules also loads `blasto:http` and `blasto:env`.
- A status outside 200 to 299 becomes JSON with `ok` false, the status and a short code.
- `blasto:elevenlabs` `textToSpeech` returns the audio as base64.
- Unit tests stay offline. [Mock server tests](tests/stdlib_sdks_mock.rs) compile each module against `127.0.0.1`. Nothing was published.

## Nested values, more methods and file formats

The source preview lets [records, lists, maps, sets and enums hold each other](docs/language/types.md#put-records-and-lists-inside-each-other). It adds [list](docs/language/syntax.md#sort-group-and-pair-a-list) and [text](docs/language/syntax.md#tidy-search-and-line-up-text) methods, and [`blasto:csv`](docs/language/core-modules.md#spreadsheets), [`blasto:yaml`](docs/language/core-modules.md#settings-in-yaml) and [`blasto:toml`](docs/language/core-modules.md#settings-in-toml). No package was added.

- A list or a map inside another value owns its contents. Reading one gives a view, and changing one means replacing it, so two names never share a value that can change. In 99 existing programs only the shared support code changed. The code for the programs themselves stayed the same.
- `JSON.parse` names the place of a bad value with field names and positions only. An inner list has the limits of any list.
- `sort`, `reverse` and the other new list methods return a copy. Using one as a statement is an error, since JavaScript would change the list.
- `indexOf` needs a fallback instead of returning `-1`, like `find`. `chars()` still returns a count, because programs already use it that way. `contains`, `toLower`, `toUpper`, `any` and `all` are second names for existing methods. A helper with a dotted name such as `menu.sort` still wins over a new method.
- The three format modules turn text into JSON text, so `JSON.parse` checks the types. They are plain Rust without a host, so they also run in tests, in browser and CGI builds and with `--target`. YAML covers what JSON can hold and rejects anchors, aliases and tags.
- A helper still cannot return a bare list, and an interface still cannot contain itself. Repair and generation refuse files with nested values.

[Nested values](tests/nested_types.rs), [methods](tests/list_text_methods.rs) and [formats](tests/stdlib_formats.rs) have their own tests, which also compile the generated Rust with warnings as errors. The TOML reader agreed with Python's `tomllib` on 180,000 changed files, about 12,500 of them valid. The CSV module agreed with Python's `csv`. Text written by the YAML and TOML writers was read back correctly by PyYAML and `tomllib`. The YAML reader differs from PyYAML where YAML 1.2 differs from 1.1, and where it rejects the features above. The WASI tests ran on Node 20 with the check for Node 22 turned off. No Worker was deployed. Nothing was published.

## Phase 2 SDKs

The source preview adds dedicated modules for PostgreSQL, MySQL, Kafka, RabbitMQ, SQS, Supabase, Firebase, Auth0, Clerk, S3, R2, Datadog, Sentry and PagerDuty. Native programs use sqlx, rskafka, lapin, the AWS SDK or reqwest. Workers use REST or an R2 binding, so those native crates stay out of the Worker build. [`blasto:mongodb`](docs/language/mongodb.md) now works in a Worker through `MONGODB_REST_URL`. [`blasto:redis`](docs/language/redis.md) was already complete and was left as it is. Keys and addresses come from environment variables. Local tests may use `http://127.0.0.1`. Nothing was published.

## Service modules for payments, messages and AI

The source preview adds REST modules for Stripe, Slack, Twilio, SendGrid, Resend, Discord, OpenAI, Anthropic, xAI, GitHub, Linear, Notion, HubSpot and Salesforce. They share one HTTP transport, so a native program uses `reqwest` and a Worker uses `fetch`. Keys stay in environment variables. `baseUrlEnv` points a call at a local test server. See [payments, messages and other services](docs/language/services.md) and [language.blastospec](spec/language.blastospec).

[Mock server tests](tests/stdlib_rest.rs) compile programs with the `reqwest` stand-in and call each module on `127.0.0.1`. A [Worker test](tests/stdlib_rest_worker.mjs) does the same through a Worker build. `blasto doc --stdlib` lists every service function, and `python3 scripts/generate-docs.py` writes those modules into `docs/generated/`. Nothing was published.

## Generated language reference

The source preview adds `blasto doc --stdlib`, `--cli`, `--errors` and `--reference`. Those dumps read the builtin table, the `blasto:*` registry, CLI help and JSON error codes. `python3 scripts/generate-docs.py` writes `docs/generated/` with Markdown, HTML, `llms.txt`, `llms-full.txt` and per-module JSON. CI rebuilds the bundle, runs [examples/docs](examples/docs/) and fails if the committed files drift. The website still publishes from its own repository. A merge to `main` uploads the `blasto-docs` artifact and skips the website dispatch when `WEBSITE_DISPATCH_TOKEN` is unset. Nothing was published.

After `#317` added `docs/language/spec-ask.md`, the committed `llms.txt` was stale and the Documentation job on `main` failed. This rebuild lists that guide and adds `spec describe` and `spec ask` to the CLI catalog.

## Documentation links and Worker Rust checks

The README now opens the [language guide](docs/language/) and the live [Blasto page](https://blasto.dev/blasto/) anchors. Broken `https://blasto.dev/docs/` links in the README and `docs/language/` now point at the matching local chapters. The [SDK guide](docs/language/sdk.md) still names the verified 0.5.0 artifact and does not invent a 0.6.0 download.

A Worker build now inspects inline `rust { ... }` blocks. It rejects `std::fs`, `std::net`, `std::process`, `std::thread`, `std::os` and the matching file, socket and process types, and it still allows a calculation. Comments and string literals are skipped. See [Where Rust works](docs/language/rust-interop.md#where-rust-works), the [Worker guide](docs/language/worker.md) and [language.blastospec](spec/language.blastospec).

## Language and type foundations

The source preview adds [`float`, `bytes`, `Map`, `Set`, `enum` with `match`, and type parameters](docs/language/types.md). `blasto:crypto` gains [`base64UrlEncode` and `base64UrlDecode`](docs/language/crypto.md#function-reference). No package was added to the compiler.

- A `float` is a plain Rust `f64`. Every operation is checked, so infinity and `NaN` stop the program instead of spreading. Inferred Rust float results now use the same finite check as `rust(float)`, so negative zero becomes zero before printing or JSON encoding. `float(n)` fails when a whole number has no exact float, including the largest 128-bit literal.
- The parser checks that a `match` handles every case, so the message names the missing one. Rust checks the types as before.
- Maps and sets use sorted Rust trees and the limits of growable lists. The order differs from JavaScript, but it is the same on every target.
- The [nested tests](tests/nested_types.rs) check canonical JSON keys and the 1,024-entry limit for maps and sets inside other values.
- `float`, `bytes`, `enum`, `match` and `new` are not reserved, so programs that use them as names keep working. `Bytes` is now reserved before a dot, like `Math`.
- A program that uses none of this keeps its generated code. Repair and generation refuse files that use it.
- `@GET` routes and browser calls still take and return only the old types. They can use the new ones inside.

The types and modules audit passed the binary tests, six integration suites, BlastoSpec checks and native and WASI syntax cases. Both targets printed `0 [0] true` for inferred negative zero, its JSON list and its comparison with zero. Cross-repository checks need sibling checkouts.

[Integration tests](tests/phase0_types.rs) build and run each feature and check the rejected programs. The [syntax cases](verification/syntax/v2.json) also run on WASI. The Worker version of the new crypto calls ran in Node, not in Cloudflare. A standalone server that uses these types was not built, since that needs a download. Nothing was published.

## Send files, try again and save together

The source preview extends [`blasto:http`](docs/language/http.md) with whole replies, base64 files, forms, retries and redirects. [`blasto:sql`](docs/language/sql.md) gains `transaction` and reads more kinds of columns. Existing HTTP calls keep their inputs, results and defaults.

- Retries and redirects are off until a program asks for them. Keys never follow a redirect to another site, and stay dropped if that site sends the call back. `reqwest` only does this for its own list of headers, so the module follows redirects itself.
- `timeoutMs` covers every try and wait. A server keeps its limit of 4 seconds.
- A transaction is one call with a list of statements. Calls share no connection, and a Worker restarts the program after each reply, so `begin` and `commit` as separate calls could not work.
- `blasto:sql` now uses the PostgreSQL, MySQL and SQLite drivers of `sqlx` directly. Its shared `Any` driver rejects dates, `NUMERIC`, `UUID` and SQLite `BOOLEAN`. A BLOB is now always base64. Before, one that held UTF-8 came back as text.
- `sqlx` cannot tell MySQL text with a `_bin` collation from bytes. The guide shows the cast.

[Mock server tests](tests/stdlib_mock_server.rs) run compiled programs against servers on `127.0.0.1`. By default a stand-in replaces `reqwest`, because `cargo test --offline` cannot download it. The ignored tests passed on Linux with real `reqwest`, SQLite and the AWS SDK. A [Worker test](tests/stdlib_worker.mjs) passed in Node with SQLite in place of D1. Column types, `null` values and transactions were also checked by hand on local PostgreSQL 17 and MariaDB 11.8. MySQL itself, live D1 and the ignored tests on macOS and Windows have not been run. Of the cloud and file modules, only `blasto:aws` accepts a local address, through `AWS_ENDPOINT_URL`. Nothing was published.

## Run programs and share values

The source preview adds [`blasto:process`](docs/language/core-modules.md#other-programs) and [`blasto:sync`](docs/language/core-modules.md#shared-values) to the core modules. Both use only Rust's standard library and work in native programs and servers.

- `run` starts a program directly, never through a shell. It refuses Windows batch files, which need one. Each output stops at 1 MiB. In a server, `run` stops the other program after 4 seconds.
- `exit` works only in a command-line program. In a server it fails like any other call, since one visit could otherwise stop the server for everyone.
- `blasto:sync` keeps text in one store behind a lock, with up to 10,000 names. It has no Worker version, since copies of a Worker share no memory.
- Tests stay offline. A test cannot start a program or depend on a value that another test saved.

The code was reviewed by reading only. Formatting, Clippy and all tests still need to pass in CI. Nothing was published.

## Sign packages as a build option

The [build](.github/workflows/build.yml) workflow can sign on a manual run on `main`. Pull request and CI builds stay unsigned. Release tags fail closed. See the [setup guide](docs/CODE_SIGNING.md).

- A signed build first checks the owner, `main` and every required setting for all three platforms. A missing setting stops it by name before anything is signed. Each signing script repeats its own check.
- Each platform has a protected environment, so a job sees only its own credentials. Windows reuses the existing Azure Artifact Signing workflow without changes.
- GPG runs last because it signs the final `SHA256SUMS`, including the MSI. A signed release publishes those exact files.
- Mac downloads stay as `.tar.gz` files. Apple cannot staple a ticket to a bare executable, so the first check needs a connection. A stapled `.pkg` would need a separate Developer ID Installer certificate.

[Offline tests](packaging/signing/test.sh) sign with a temporary GPG key on Linux CI. They reject missing settings, a wrong fingerprint and a changed file. Real Apple, GPG and Azure credentials have not been used with this option. Run a signed rehearsal before the first signed release. Nothing was published.

## Run the queue with Blasto Node

The [Node guide](docs/blasto-node.md) now points to the public Node overview and no longer documents private queue settings. The benchmark guides now link to `blastoinc/blasto`. Current prompt
checksums changed with the link. [Archive checks](benchmarks/open-model/archive_prompts.py)
restore the original link in memory to verify past runs against their saved hashes.

The offline queue and benchmark tests passed. No live queue or model ran.
Checking the old command alias still requires Blasto Core.

## Option 2 hosting guidance

Reviewed the Worker and Docker examples, v5 contracts and project handoffs at main `1e7c204`. The [hosting plan](docs/self-hosting.md) adds no schema or runtime changes. Static review covered links and licensing scope. Implementation and cross-host checks remain open. The website lives separately.

## Check pull requests across hosts

The [optional Python adapter](.github/scripts/vcs_provider.py) defaults to GitHub for an owner and repository name. A Git URL selects the host, and an explicit provider overrides it. Pass a bearer token directly to the client. The four repository bindings assume matching names under `blastoinc`. Existing GitHub setup and repair tools keep their own settings.

[Bitbucket Pipelines](bitbucket-pipelines.yml) and [Origin CI](origin.ci.ts) share the Linux build and tests. The [Origin manifest](.origin/actions.yml) lists the adapter operations. Origin lists checks by commit and can request a rerun of an eligible check. Cancel from the CI page. Origin supports merge and squash, and a merge may include earlier pull requests in a stack. On Bitbucket an open pull request alone leaves mergeability unknown. No job merges or publishes.

Nine mocked adapter tests, the setup assertions and seven repair PR tests passed locally. Both YAML files parsed and the shell and Origin entry point passed syntax checks. Hosted runs, live API calls and the Rust 1.88 build remain unverified.

## Separate the marketing website

For PR #277, merging `0e7980e` kept all three conflicting files under `website/` deleted. Before this note, the non-website changes matched the patch from `main` exactly. The conflict marker scan, whitespace checks and JavaScript syntax checks passed. GitHub Actions will run the full checks.

The site build and deployment moved out of the compiler workflows. The six rules now sit beside their saved reports in `spec/website/`. The workstream check still builds the tour programs on native and WASI. Local checks cover JavaScript syntax, fixture identity and workflow structure. The full Rust and Node suites await GitHub Actions.

## Run a small batch of local work

The [VM kit](tools/Blasto-VM-Paced/HANDOFF.md#3-check-readiness-and-stop-for-the-owner) stops on a full page of 100 open PRs before filtering stream branches. A simulated GitHub response reproduced the missed stop. The updated test accepted a short page of 99 stream PRs and kept the queue on hold when one of those entries was a coordinator PR. The kit still checks the original runner hashes. The changes in [#248](https://github.com/blastoinc/blasto/pull/248) and [#250](https://github.com/blastoinc/blasto/pull/250) require a separate compatibility review before live use.

The [queue guide](tools/work_queue/README.md#start-with-three-jobs) now reflects [the new limit](https://github.com/blastoinc/blasto/pull/248). The total and each stream accept 0 through 12. A fresh queue still starts with one job overall and six slots per stream. All 21 offline tests passed. A preview listed 100 tasks with four slots per stream. No live jobs ran, so account capacity remains untested.

The [optional queue](tools/work_queue/README.md) lets one person choose how many Blasto, Spec and AI jobs can run at once. A local zero pauses new jobs for that stream. An existing PR or a pause on main still takes priority. The runner exports source copies, keeps candidate patches private and leaves integration to the coordinator.

After copying each job, the runner rechecks protected main and open PRs before reserving a slot. It leaves the local limits lock free during those checks. On Linux with Python 3.13.5, all 20 offline tests passed. Three new tests reproduced the problem before the fix using mock GitHub replies and worker launches. They cover a new main commit or stream PR during copying and a coordinator PR between launches. Remote changes after the final check can still race with a launch.

In an earlier run on Linux with Python 3.12, 17 offline tests passed. These include pausing during setup, recovery after an interrupted settings write and rejecting changes to all existing files, including embedded tests. A separate simulation used fake GitHub and Codex commands to process 100 different tasks with five running at once. It saved 100 reports and patches. A second run submitted zero jobs. The original checkout stayed unchanged. No real sessions ran. This does not establish account capacity, model quality or the result of a live launch. Keep the queue on a dedicated machine because the CLI write sandbox does not isolate reads.

## Follow one business rule from question to repair

With [two full discounts open](ai/README.md#which-reopened-price-comes-first), changing one scenario ID switched the first question in two of four batches. Reversing the files changed none. The [same 12 synthetic preferences](ai/README.md#does-renaming-a-reply-help) gave four wanted questions, six wrong ones and two interruptions each time. Two owners gained their preferred question and two lost it. The shop prompt stayed at 509 UTF-8 bytes. No model ran and no owner decision or selection rule changed.

All eight offline AI suites passed over `80176b3`. An independent replay checked 288 combinations of names, file order, coverage and pauses.

Keeping both names for the second price changed the first question in one of four batches. One owner gained their preferred question and one lost it. One pause hid both names. An independent replay checked 384 combinations of prices, names, pauses and reply order. Next, check what happens when one of the names is already used by a covered example.

When a [reopened price had no saved reply](ai/README.md#what-if-the-reply-for-501-cents-is-missing) in the batch, [asking about rounding](ai/README.md#ask-about-rounding-or-wait) helped four fictional owners, interrupted four and gave four the wrong question. Waiting gave four correct silences and missed eight wanted questions. Restoring the reply under a new name brought back the exact question in all four batches with either choice. The shop prompt stayed at 509 UTF-8 bytes. No model ran or pricing decision changed.

All eight offline AI suites passed over `edc5184`. A separate replay checked 252 combinations of pauses and reply order. Supplying an unreadable path stopped the entire review. Next, reopen two prices at once and check whether renaming a reply changes which question comes first.

After two full discounts were paused, a [third price](ai/README.md#ask-at-a-third-price-or-wait) prompted four wanted reminders, two interruptions and two wrong questions across eight synthetic preferences. Pausing all three prices let the shop ask two wanted questions about other discounts. It missed four reminders, twice in silence and twice with the wrong question. Reopening one earlier price restored its question in all four batches.

The [walkthrough](ai/README.md#reopen-one-of-three-prices) and 192 separate combinations of pauses and reply order passed over `aa3db87`. The shop prompt stayed at 509 UTF-8 bytes. Only the test sees the preferences. No model ran. The owner still decides when to reopen a price. Next, try a missing reply for that price.

The [shop exercise](ai/README.md#would-a-reminder-at-another-price-help) compares ten synthetic preferences. Pausing 100% off one price gave five wanted reminders, three interruptions and two wrong questions. Listing every full discount in the batch avoided all three interruptions but lost all five wanted reminders. The shop stayed quiet three of those times and asked the wrong question twice. The prompt stayed at 509 UTF-8 bytes. No model ran. Each pause still applies only to the exact price and discount the owner lists.

All eight offline AI suites passed over `d4d0b13`. Separate work on the same base checks a missing slot in `remove` and a changed greeting request limit. The guarded removal should still offer a fallback. Stale greetings should leave both cart reports visible.

In the [website comparison](ai/README.md#did-the-second-cart-stop-charging-for-free-items), the second cart corrected a charge for free items. Swapped request numbers skipped the first greeting. Restoring them showed that the failed visit was new. The comparison requires two complete reports for that rule and keeps paths and measured values private. All eight offline AI suites and 256 synthetic comparisons passed over `64a5152`. No model ran or owner decision changed.

Separate work on the same base checks that a new greeting revision skips stale reports without hiding a cart failure. A draft still needs review with `--against`. The Blasto checks cover a failed `set` at the list index and text limits and the guarded `trySet` fallback.

The [two website checks](ai/README.md#check-two-sets-of-carts-and-greetings) show a charge for free items in the first cart and a failed visit in the second greeting. Swapping two request numbers skipped the entire first greeting. Restoring them revealed a failed `override`. All eight offline AI suites passed on the changes over `3587a37`. Both Spec checkers agreed on 81 synthetic groups. The explanation omits paths and reported values. No model ran. Video playback still needs a decision.

In separate checks on the same base, the Spec walkthrough showed that the second cart corrected `free` while the first greeting was stale. The Blasto change pointed to `push` in `addPlum` at line 3, column 11 when the list was full. The `tryPush` fallback still worked. Both Spec suites and 177 focused Blasto tests passed on their respective changes.

The [two restaurant folders](ai/README.md#compare-two-restaurant-folders) show a correction and a new mistake on the same Reserve button. The second sample waits for verification but still shows the button after the link is removed. Its missing confirmation report leaves the first failure visible. The comparison uses both Spec checkers on each folder and keeps paths and private text out of the explanation. All eight offline AI suites and both restaurant tests passed on the changes over `a87d2e3`. Both checkers agreed on 128 separate synthetic groups. No model ran. Link checks, build approvals and booking decisions stay with people.

The [restaurant explanation](ai/README.md#check-all-three-restaurant-rules) now shows Reserve, test builds and table confirmations from one folder check. The sample failed three native examples and skipped all three missing WASI reports. A bad report hides only its own results. All eight offline AI suites and both restaurant tests passed with the changes on base `239eee5`. Both Spec checkers agreed on 81 synthetic groups. No model ran. The explanation cannot verify the destination, approve a build or assign the table.

In the [Reserve comparison](ai/README.md#check-both-reserve-reports), native showed a link before verification and WASI hid a verified link. The explanation names both failures and skips only the target whose report is missing or invalid. All eight offline AI suites and both restaurant tests passed with the changes on base `178d25e`. A separate check covered 529 synthetic pairs. Fresh runs matched all eight Reserve examples. No model ran or link opened. The owner still checks the destination.

The [installation plan](PLAN.md#11-installation-and-package-manager-rollout) now points to the published 0.5.0 release. The local release build created, checked and built the sample project. Running it printed `Hello, Blasto!`. WinGet verification remains separate.

On `165c09f`, [checking both confirmation reports](ai/README.md#check-both-confirmation-reports) identified two failures when neither version confirmed the last table. Correcting one kept the other failure visible. A missing or invalid report skipped only its three examples. All eight offline AI suites passed with the local changes. A separate replay checked 225 pairs with reversed rows and a failed test build. Fresh native and WASI runs matched all six counts. No model ran or booking changed.

In the [restaurant build comparison](ai/README.md#check-both-restaurant-builds-together), native allowed a test build before approval and the WASI report was missing. The explanation names the failed `pending` example and the skipped target. A bad final input withholds only that target’s results. All eight offline AI suites and the restaurant growth test passed on `4ced36b` with the local changes. A separate replay covered 361 pairs without exposing private text. Fresh native and WASI measurements matched all eight build examples, even when a separate confirmation example failed in a copy. No model ran or approval changed.

The Reserve button story asks whether the booking link goes to the right restaurant. Blasto can test whether the button waited for the owner’s check. The owner still has to open the link. The local D1 round trip preserved the document byte for byte, and native and WASI rendered the same page. The blog index and article fit phone and desktop widths.

In the [last table example](ai/README.md#did-anyone-get-a-confirmation), two requests got no confirmation. The offline explanation identified `two` even when both other restaurant reports were missing. Two confirmations withheld the entire report, including an earlier failure. The Reserve and test build failures stayed visible. All eight AI suites passed on the local change over `467e5c4`. A separate replay covered 16 combinations across native and WASI and rejected 48 invalid reports without exposing private text. No model ran or booking changed.

On `2054a58`, the [Reserve example](ai/README.md#did-reserve-appear-too-soon) showed the link before the owner verified it. The explanation identifies the failed `unchecked` example even when the test build report is missing. A missing or stale Reserve report skips all four examples. Both restaurant commands use the same checks on Spec’s results. All eight offline AI suites passed. A separate replay covered 32 combinations across native and WASI and withheld all 34 malformed reports. No model ran or link opened.

The [restaurant test build](ai/README.md#did-the-test-build-wait-for-approval) failed `pending` when a sample allowed a build before owner approval. A missing Reserve report left that failure visible. A stale input in the build report made the whole build unchecked. The explanation uses Spec’s checked IDs and fixed wording. All eight offline AI suites passed. A separate check covered 32 combinations across native and WASI and withheld all 24 malformed cases. No model ran or approval changed.

In the [tour comparison](ai/README.md#which-tour-build-missed-a-seat), both builds missed the same seat on one trip. Only WASI missed a seat on another. The cart and tour explanations now use the same checks on Spec’s failure lists. Changing one wrong count identified a disagreement without hiding either failure. Missing or invalid evidence withheld the comparison. All eight offline AI suites passed. A separate replay checked 125 combinations of results and 24 invalid reports. No counts or paths appeared in the explanation. No model ran or owner decision changed.

In the [cart comparison](ai/README.md#which-cart-still-charges-for-free-items), both reports charged for free items. Spec found no difference between their totals. Checking each failure list exposed the shared mistake and identified the remaining failure after one correction in either order. Missing or invalid evidence withheld the comparison. All eight offline AI suites passed, along with 256 synthetic pairs of reports. The explanation uses fixed wording without totals or paths. No model ran.

On [four synthetic trips](ai/README.md#ask-again-when-the-guide-suggestion-returns), a guide suggestion went quiet and then returned. Repeating the question helped twice and interrupted twice. Across ten scored third visits, including trips where the suggestion mentioned tickets or stayed quiet, repeating when guides came up again recovered four wanted reminders and added three interruptions. Neither choice switched rides. All eight offline AI suites passed. Only the test remembers visits. The prompts, default and operator decisions stayed unchanged.

On [eight synthetic trips](ai/README.md#ask-again-when-the-suggestion-changes), the suggestion changed to guides while the bus list stayed the same. Compared with waiting for a confirmation or withdrawal, asking again recovered four wanted reminders and interrupted three people. One preference was undecided. Both choices respected pauses and settled counts. All eight offline AI suites passed. Only the test keeps visit history. The default stays unchanged pending evidence from operators.

The tour example connects the homepage, quick start, one-page PDF and repair guide. The guide rides free but needs a seat. The three [examples](spec/website/tour.blastospec) are written by a person. Blasto calculates the counts when we build the page. Switching groups changes the visible result without sending data or calling a model.

When a guide withdraws a confirmation, the dispatcher may still be working out who will ride. On 18 scored [synthetic third visits](ai/test-tour.mjs), asking after either change recovered two wanted reminders and caused two more interruptions compared with asking only on confirmation. Two visits had no stated preference and stayed out of the score. Only the test remembers earlier visits. Keep the default until there is evidence from real operators.

On `df608a2`, [waiting for a guide to confirm](ai/README.md#ask-again-after-a-guide-confirms) avoided four interruptions and missed four wanted reminders compared with always asking again. Twelve synthetic visits had an open count. All three choices stayed quiet on eight more visits with a pause or an answer. All eight offline AI suites passed. Only the test remembers earlier visits. These paired examples cannot tell us when a real dispatcher wants a reminder, so the default stays the same.

On base `e0b6adc`, [asking again](ai/README.md#ask-again-on-the-next-visit) recovered four wanted questions and added four interruptions across eight synthetic visits with the count still open. On eight more visits, both approaches respected every pause and settled count, even when three dispatchers wanted another check. Neither switched rides. Only the test remembered the first question. The prompts, default and operator decisions stayed unchanged. No model ran.

All eight offline AI suites and `node ai/check-workstreams.mjs` passed with Node 24.22.3. The tour test excluded 22 invalid samples from scoring. A temporary copy passed 126 reminder calls and rejected 160 invalid calls without printing questions or private text.

On base `b115cc2`, an [optional reminder](ai/README.md#when-does-a-reminder-help) raised wanted questions from five to eight and interruptions from three to four on 16 synthetic trips. It never switched rides or reopened a settled count. Both replies must pass validation. The default and prompts stayed unchanged. All eight offline AI suites and `node ai/check-workstreams.mjs` passed with Node 24.22.3. The tour test excluded 20 invalid samples from scoring. No model ran or operator decision changed.

On base `7673065`, [pausing both questions](ai/README.md#what-changes-when-both-questions-wait) avoided three interruptions and lost five wanted questions compared with deferring one ride. Across the 16 synthetic trips, both choices missed two more questions when a reply suggested paid tickets or stayed silent. The existing choices cover both cases. The default and prompts stayed unchanged. All eight offline AI suites and `node ai/check-workstreams.mjs` passed with Node 24.22.3. The tour test excluded 18 invalid replies from scoring. No model ran or operator decision changed.

On base `bf80022`, [staying with one ride](ai/README.md#ask-about-the-other-ride-or-wait) avoided three interruptions and missed seven wanted questions on 16 synthetic trips. The default still asks the other question when useful. Both replies must pass review. All eight offline AI suites passed with Node 24.22.3. The prompts stayed at 266 and 265 UTF-8 bytes. The CLI rejected 27 invalid samples under each of five choices without credit for silence. No model ran or decision changed.

On base `f502fc6`, [choosing the ride to discuss first](ai/README.md#choose-which-ride-to-discuss-first) changed four questions on 16 synthetic trips. The default gave six wanted questions and the local choice gave seven. Two changes helped, one missed the operator’s preferred direction and one still interrupted. Both orders gave two correct silences, missed two questions and interrupted twice. No model ran in the test. No decision changed.

All eight offline AI suites passed with Node 24.22.3. The prompts stayed unchanged at 266 and 265 UTF-8 bytes including newlines. The default and both explicit orders passed all 36 pairs of states. A temporary copy rejected 162 command lines with missing, malformed, stale or altered replies without printing a question or private text.

On base `cfc156b`, [the round trip](ai/README.md#the-ride-back) keeps outward and return answers separate. Both replies must pass review before the assistant asks one question. The prompts use 266 and 265 UTF-8 bytes including newlines. All eight offline AI suites passed with Node 24.22.3. The tour test covers all 36 combinations of answers and deferrals, swapped replies, stale revisions and extra fields.

Ten handwritten round trips gave 20 chances to ask or stay quiet. Following each field gave four wanted questions, two correct silences, two misses, two wrong topics and ten interruptions. After review there were three wanted questions, eleven correct silences, five misses and one interruption. Four misses came from silence or a suggestion about paid tickets. Asking about the outward trip first interrupted an operator who wanted the return question and missed that question in the same review. No model ran. No owner decision or spec changed.

On base `485ed98`, the [two-guide exercise](ai/README.md#two-guides-assigned-one-riding) asks how many ride even when the operator has said yes. The 252-byte UTF-8 prompt includes the final newline and neither rider counts nor seat totals. In ten handwritten trials, acting on the suggested field gave two wanted questions, one correct silence, one miss, one wrong topic and five interruptions. Local review gave two wanted questions, five correct silences, two misses and one interruption. The two misses came from a paid ticket suggestion and a silent reply. These are development examples. No model ran or decision changed.

All eight offline AI checks passed with Node 24.22.3. `node ai/test-tour.mjs` checks both prompts and rejects stale, swapped or malformed replies and private fields even after a decision. The homepage uses the existing Blasto calculation to show four, five or six seats for four guests depending on how many guides ride. Its 11 tests passed on native and WASI. This illustration leaves the three saved cases unchanged.

On base `a16b5e4`, [the offline assistant](ai/README.md#ask-about-a-tour) used one fixed booking and an earlier trip with no guide. The prompt used 236 UTF-8 bytes including the final newline. It contained no seat totals or review decisions. On eight handwritten trials, `node ai/test-tour.mjs` showed one wanted question, stayed quiet correctly four times, missed two questions and interrupted once. It rejected stale replies and replies with answers or approval fields separately. No model ran.

On base `b3f8c88` the guest-only implementation failed both groups with guides. The [saved suggestion](docs/CHANGE_REVIEW.md) passed the two original tests and the separate two-guide case on native and WASI builds. We checked all three corrected counts against the spec on both targets. The class example stays in the guides, where zero remaining seats and the decision to offer a waiting list are separate.

The homepage and 67 guide programs matched on both targets. Chromium checked the selector with mouse and keyboard from 320 to 1600 pixels and the five repair steps at phone and desktop widths. With scripts disabled the seat selector still worked. The one-page PDF has selectable text and three links. No live booking, account setup or change to the restaurant article is involved.

## Check what a web build exposes

With this change applied to `291f73e`, checking the menu against `/menu` passed. Adding a second public route without changing the expected list failed before output creation. The source preview checks the complete path set on request. It never filters the app or changes the code. Without the option, every declared GET remains public. An unchanged path still needs a separate test for its answer. See [current limits and tests for ten risks](PLAN.md#web-safety-checks).

The JSON headers apply to application replies, including errors, from native HTTP, CGI and the Worker adapter. A proxy, a custom wrapper or a server rejecting malformed traffic can return its own headers. The native server now keeps a caught handler panic out of standard error by default. Monitoring still reports limited events. Unresolved database, network and process calls give fixed advice without echoing arguments. Existing local helpers with the same names keep working. No host permissions, login or write routes were added.

Linux, Rust 1.88 and Node 24 passed formatting, Clippy, 402 Rust tests including the five extra WASI checks, 31 syntax programs on both targets and 65 expected failures. HTTP and Worker checks each passed 606 prices. The local trial, CGI, 24 greetings, JSON decoding and 67 guide programs passed. Local Worker tests used checked host templates with route metadata and compiled WebAssembly. A regression test keeps a moved annotation out of the comparison when checking a trial. The locks for the compiler and generated server need separate advisory checks. Recheck them before release.

## How Blasto started

[Chris’s story](GOALS.md#how-blasto-started) credits Charlie for the dinner suggestion and Serhii Antifieiev for the Slack conversations that helped expand the project. The homepage keeps the story after installation, just before the footer. The README keeps the same short note before the license. The longer version links to the model study, and the quick start shows why a ticket total needs a test. An earlier handout also included the story. The current PDF focuses on the business rule.

On base `14cafbc`, the homepage and 64 guide programs matched on native Linux and WASI. The offline AI and combined project checks passed. Chromium checked the rendered docs, the story link and layouts from 320 to 1600 pixels. The printed PDF fits one page. The language, command line and roadmap stay the same.

## Share a one-page vision outside the workspace

The homepage, goals and README link to the same [one-page PDF](https://blasto.dev/blasto-vision.pdf). The current handout uses a tour booking. It separates the checks you can run from our goal of rebuilding apps. Blasto Vibe is planned as a private workspace the owner controls. The PDF has selectable text and HTTPS links. Checked the rendered page and confirmed it has no JavaScript or file attachments.

The site build checks the links and PDF file markers. The public comparison checks the PDF content type and exact bytes in addition to the daily pages and RSS.

## Show the vision and publish daily updates

The original homepage used a pottery waiting list to connect the tools. The tour example above replaces it. The class exercise remains in the guides. Blasto Vibe is still planned. The website and CLI downloads are separate. The new shared menu uses local imports from the current compiler.

Daily updates are reviewed public notes, distinct from private progress reports. The first three dates use [the cart](https://github.com/blastoinc/blasto/pull/4), [TypeScript-style syntax](https://github.com/blastoinc/blasto/pull/129) and [the seat counter](https://github.com/blastoinc/blasto/pull/147). Blasto renders the page and RSS from one input. Each date has a stable link. No runtime requests, tracking scripts or subscription accounts are needed.

The December 21 update uses [Spec #187](https://github.com/blastoinc/blasto/pull/187) to show why a four-seat total still needs a confirmed guide count. The source preview names the missing count and leaves the decision to the tour operator. `node website/test-updates.mjs` passed. `prepareUpdates` returned December 21 in New York and preserved all three earlier entries.

Check the order, time zone boundaries, rejected input, escaping and native/WASI output in the docs suite. Compare all five headers. Local Chromium checks covered 17 widths from 320 to 1600 pixels, the update links, class exercise, repair walkthrough and browser demo. The existing release commands and workflow files are unchanged.

## Rebuild a seat counter and test it independently

The [offline exercise](ai/README.md#rebuild-and-test-a-seat-counter) starts with the checked limits for a five-seat class and a separate assumption that each guest takes one seat. It builds a fresh Blasto program without reading the old source. The builder gets no test cases. The checker receives measured reports for native Linux and WASI. No model, service, teacher decision or Spec format change is involved.

Both the rebuilt program and a deliberately broken program passed the two saved examples on both targets. A separate table for all six legal counts caught the broken program at one, three and five guests. Both programs rejected six guests with the expected message. The teacher’s question about five arrivals still needs review. The full check also rejects an unknown rule, a stale revision, changed limits and test cases passed to the builder.

On base `2b600cd` the offline assistant checks, cross-project tests, 41 native-backed Spec tests, website demos and 64 guide programs passed. Chromium checked the new homepage text at five widths from 320 to 1440 pixels. The [next milestone](PLAN.md#rebuild-and-test-from-spec) is a portable rule understood by two builders. The current experiment covers one calculation and cannot regenerate a whole app.

## Blasto Vibe roadmap

[Blasto Vibe](PLAN.md#blasto-vibe) would bring the [three tools](GOALS.md#blasto-vibe) together for people who prefer conversation, code or both. The plan separates setting up Blasto Vibe from deploying an app. Prioritize a quick, guided setup. Blasto would provide software and updates. Each owner would control their own workspace, choosing a model and permissions per project.

The default workflow pairs Blasto AI with Spec and the compiler. An existing team could keep its own tools and start with one rule. Checked the existing class example with two arrivals and three seats left. The offline assistant and cross-project checks passed, including the wrong count and its correction. The local site verified the greeting, three browser demos and 64 guide programs on native and WASI. Its Roadmap and Vision links already point to the updated files. These checks exercise existing tools. Blasto Vibe setup, provider connections, isolation and recovery tests remain future work.

### Remember the right services for each task

On base `91a404d`, the [offline Blasto Vibe exercise](ai/README.md#review-an-apps-services) suggests a build service for Alder & Ember’s mobile builds. The shop already lists it. Only the service status varies in the two build prompts (184 and 182 UTF-8 bytes). The exercise uses invented labels and handwritten replies. It never sends a prompt, creates an account or stores a key. Missing or conflicting references stop the review.

In six synthetic cases, the assistant asked the wanted question twice and correctly stayed quiet twice. It missed one question and chose the wrong topic once. This measures the local review of saved replies. It tells us nothing about which provider a model would choose. The [roadmap](PLAN.md#what-each-app-needs) covers guided signup and secret storage. Both remain planned.

### Switch mobile build services in one app

On base `dd04fc3`, [the second restaurant sample](ai/README.md#review-an-apps-services) asks about a second build service. The original still asks about the first. Both use the same 184-byte prompt. The offline checks rejected stale revisions and mismatched services. Six fresh handwritten trials produced two wanted questions, two correct silences, one missed timing question and one unwanted account question. The AI and combined checks passed. Whether to ask about timing remains open. No model ran. No service changed.

### Stop asking about an account once it is connected

On base `2100750`, [Alder & Ember’s third sample](ai/README.md#review-an-apps-services) lists the second build service as connected. Even a repeated account suggestion stays quiet. Each saved reply file must match the connection status, so renumbering a stale reply for that service fails. The 182-byte build prompt matches the shop’s. No model ran and no build was authorized.

Of six new handwritten trials, three wanted silence and three wanted a timing question. The default stayed quiet. Asking about timing only when suggested helped twice, stayed quiet correctly twice, missed once and interrupted once in a separate test. The [owner’s choice](ai/QUESTIONS.md#restaurant) stays open. The offline AI and combined checks passed.

### Drop the old build label after a disconnection

On base `5335921`, [Alder & Ember’s fourth sample](ai/README.md#review-an-apps-services) shows the second build service as disconnected. The previous label and account question stay out of the review. Both files must match the selected status. The build prompt uses 185 UTF-8 bytes. In six handwritten trials silence helped three times and missed three questions. Treating the service as recommended would have shown three unwanted questions. The offline AI and combined checks passed. No model ran. Signup and build approval remain [owner decisions](ai/QUESTIONS.md#restaurant).

### A year at Alder & Ember

[Our Website Started in a Facebook Group.](https://blasto.dev/blog/the-last-table/) follows a fictional high-end Wagyu steakhouse through a year of changes. The [walkthrough](docs/showcases/steakhouse.md) starts with a Facebook post. Jo and Maya add a hosted website, an OpenTable link, a Google Business Profile and iPhone and Android apps with private test builds. These are proposed uses of Blasto Vibe. The original article URL stays the same.

Two interactive choices use Blasto functions at build time. All eight Spec examples matched native and WASI output. They model a verified booking link and owner approval for a private build. They cannot verify an account or create a reservation. The separate last-table exercise remains available below the story.

Further blog articles use dated, reviewed exports. The build reads files and passes the original text to Blasto before collecting summaries. Blasto renders the article, escapes text and links evidence to this repository. Publication still requires human judgment about the evidence. Daily notes stay separate.

The Agent Foreman article mentioned the demo and setup guide, but readers had to copy their addresses. Its header now links to both. The template fixes the destinations for that article only. Native and WASI HTML matched. Both links took keyboard focus at 320, 360, 768 and 1440 pixels. The index and the two restaurant pages stayed byte for byte the same. Check the links again after publication.

The compiled Blasto program renders the [blog index](https://blasto.dev/blog/) and article from a reviewed JSON snapshot pulled from a local Cloudflare D1 database. Visitors read static HTML without a database call. No production or remote D1 database changed.

The dining demo reuses one menu for two screen sizes. Check that **Tomorrow** replaces charred asparagus with wild mushrooms in both previews. The separate test runs the article’s count on native and WASI. The [three examples](spec/website/steakhouse.blastospec) require both targets to show no confirmations for zero requests and one confirmation for either one or two requests. Concurrent bookings, retries and recovery still need a real booking system.

The reference, contact page and missing page now come from Blasto too. The reference works with scripts disabled. On Linux, native and WASI output matched for the full guide and both blog pages. Chromium loaded the guide at six widths with and without JavaScript. I checked code and Markdown copying with scripts on. At 21 widths from 320 to 1,600 pixels, changing nights updated both menus and selecting two requests showed one confirmation. Neither control sent a request.

[All website logic in Blasto](PLAN.md#write-the-website-in-blasto) remains a goal. JavaScript still runs browser controls, the demo host and the Worker request checks. Node.js coordinates builds and tests.

## One place to change the four goals

The [workstream priorities](docs/handoffs/PRIORITIES.md) separate language, Spec, AI and coordination. Each points to current evidence. A scheduled coordinator reads the reviewed copy on main. Pausing work, merges, the site or packages is independent. The file cannot grant permissions. The limits apply to coordinator decisions. Manual workflows retain their own checks.

Checked the four sections, three delivery settings and local links. This change has no effect on the compiler, website output, registry credentials or GitHub Actions permissions.

## Choose how to run a calculation

**Source preview after 0.5.0.** The [server](docs/language/web.md#run-requests-in-parallel) accepts `--threads` at startup. One thread handles requests by default. Two to 64 workers can run separate handlers at once. The shared connection limit stays at 64. A five-second network timeout leaves running calculations uninterrupted. Local hotfix trials stay on one thread.

For a native command-line program, [`parallelMap`](PLAN.md#concurrency-is-a-separate-choice) divides a list among workers. Ten [parallel map tests](tests/parallel_map.rs) covered result order, named helpers, records, empty inputs, checked overflow, shared limits, nested calls and unsupported targets. A separate Linux check confirmed overlapping work on 2–8 threads. The localhost server answered a second client while the first was still sending headers. Its two-worker build also ran pairs of handlers at the same time. Measure request throughput and list processing separately before claiming a speedup.

## Check a spec in the Blasto executable

The [source preview](spec/README.md) adds `blasto spec check` to the shared CLI after 0.5.0. Every package builds or launches that binary. It checks one file, prepares a plan without answers, compares revisions, reviews an open question or checks saved reports across formats 1–4. The native checker uses existing Rust dependencies. The npm launcher still starts with Node.js.

The checker reads regular files up to 64 KiB each. It rejects duplicate keys, ambiguous integer spellings and linked baselines. Windows requires a baseline without other readers. Separate trusted runners choose what to execute. A successful report check establishes agreement on the supplied examples. It cannot establish who collected the results, approve a change or prove the whole app correct.

On Linux from main `d9e09e9`, all 370 Rust tests passed with the five optional WASI cases included. The 37-test Spec suite passed with native and reference comparisons enabled. All 12 CLI integration tests passed from the Cargo package. The extracted Linux binary ran with an empty PATH and the offline npm installation passed. The build checks now exercise the MSI after repair, the SDK and the Docker image in their respective workflows. Verify each channel before announcing a release.

The browser and Worker tests require the native checker for all eight [draft website cases](spec/website/). The guide checked 64 programs on native and WASI. Chromium checked links, layout, keyboard controls and playback at six widths from 320 to 1440 pixels. The shared check ran the class, cart, shop and catalog examples offline. No release is part of this change.

## Describe an app from its specs

[`blasto spec describe`](spec/README.md#describe-an-app-in-plain-words) is a source preview. It reads `.blastospec` files, or older `.json` ones, from a folder or a list. By default it works offline and prints four sections: purpose and users, key actions and workflows, sign-in, safety and runtime, and what is missing or undecided. Only `--ai` sends the specs to one AI and prints the AI and file names before sending. `--ai` alone keeps the automatic choice, and `--ai claude`, `--ai codex` or `--ai saved` picks one. `blasto spec check` stays offline with the same messages and exit codes.

- A saved `blasto connect ai` choice goes through the existing [model adapter](src/model.cjs) in a new plain text mode. Code suggestions keep their 64 KiB limit and JSON replies.
- Otherwise it runs `claude -p` or `codex exec` from an empty private folder, without API keys from the environment. Claude gets no built-in tools. Codex runs without its shell tool in a read-only sandbox.
- [CLI tests](tests/spec_describe.rs) use fake programs on Linux and macOS. [Adapter tests](tests/model.mjs) use fake replies. They check what is sent, including which file wins when a spec has both endings and the request for formal Spanish. They cannot judge how well a real model writes. No real model was called.
- Remaining work: try real models, check the Windows launchers and add the command to the separate website.

## Ask a question from the specs

[`blasto spec ask`](spec/README.md#ask-a-question-about-the-specs) is a source preview. It reads the same `.blastospec` and `.json` files as describe, then answers from matching items without a model, network or key. `--json` prints the matches and any count. `--language es` writes Spanish with formal usted. The switchable `spec_ask_check` in [BlastoSpec enforcement](docs/blastospec-enforcement.md) reports a spec that does not describe this command.

## Check that two apps agree

The [service contract preview](spec/README.md#service--cross-repo-contract-specs-version-5) compares what one app provides with what another needs. It also lists changes that could break existing callers. The Node checker has no dependencies and is separate from the native `blasto spec check`. It reads files only. Native support, sign-in changes and removed request fields remain future work. On Linux, all 16 contract tests passed on Node 20.19.2, 22.24.0 and 24.24.0.

## Check a feature with several rules

On `ad7373a`, [one folder check](spec/README.md#check-all-six-restaurant-reports-together) now covers all 30 examples with `--restaurant both`. A stale native Reserve input and missing WASI confirmations skipped seven examples. The WASI build still failed `pending`. Restoring the confirmations file exposed the lost table again. Both checkers agreed with individual checks in either order. All 55 standalone and 76 paired tests passed with synthetic reports. Next, compare both targets when they lose the same confirmation.

On `2054a58`, [checking the two restaurant test builds](spec/README.md#check-both-restaurant-test-builds) kept the other target’s `pending` failure visible when either file was missing. Reserve still failed `unchecked` on the target with no build report. A stale final input hid the earlier build failure until the report was restored. Both checkers matched individual results in either order and kept paths, inputs and answers out of the group summary. All 54 standalone and 75 paired tests passed with synthetic reports. Next, check both sets of restaurant reports alongside the cart and greeting.

On `652e0fd`, [one stale cart and a missing Reserve report](spec/README.md#restore-a-stale-cart-and-a-missing-reserve-report) left eight examples unchecked. The other cart, the WASI tour and the restaurant’s `pending` example still failed. Restoring either report left only the other four examples skipped. Both checkers matched individual results in either order. All 53 standalone and 74 paired tests passed with synthetic restaurant reports. Next, compare the build rule on native and WASI.

On `a38c793`, [swapping Reserve and build reports](spec/README.md#swap-the-reserve-and-build-reports) skipped eight examples while both cart failures and the WASI failure stayed visible. Restoring either report left four examples skipped. Restoring both exposed all four failures. The two checkers agreed on the individual results and the group in both orders. The 52 standalone and 73 paired tests passed with synthetic restaurant reports. Next, try a stale cart alongside a missing restaurant report.

On `12684f1`, [eight reports](spec/README.md#check-all-eight-reports) covered 29 examples. A missing greeting and a bad final build ID left eight unchecked. Repairing the ID exposed the build failure alongside the offline cart and WASI tour failures. Both checkers agreed with individual checks in both orders. The 51 standalone and 72 paired tests passed. The restaurant results are synthetic.

On `e329464`, [fixing the browser cart](spec/README.md#what-changes-when-you-fix-one-cart) left `free` failing in the offline cart and `one-guide` failing on WASI. A stray ID kept all four greetings unchecked. Restoring the report brought the group to 16 passes and the same two failures. The existing checkers agreed in both orders. The test uses copies of saved reports.

On `d229261`, [two carts charged for a free item](spec/README.md#what-if-both-carts-charge-for-the-free-item) in copies of test reports. The WASI tour also miscounted a guide. Both checkers identified all three errors while skipping four greetings. A requested file was missing (exit 1). Omitting it deliberately kept the mismatches visible (exit 4). The reference passed 50 tests and the paired suite passed 71. Repeating the check with copies of fresh measurements from offline and Chromium carts, the greeting and both tours gave the same results in three orders. A comparison between two carts can miss a shared mistake. Check each against its own examples.

When running just three [website tests](spec/test.mjs) on Node 24.22.3, the last test could lose its temporary report folder. Registering the optional website tests synchronously keeps cleanup after the tests. With the compiled checker, `node --test --test-name-pattern="missing cart price|tour seats, cart totals|assigned guides" spec/test.mjs` passed all three with `BLASTO_SPEC_TEST_CLI=target/release/blasto`. The full paired suite passed 61 checks. No checker behavior changed.

On base `bf80022`, [the missing cart price](spec/README.md#find-a-missed-seat-when-the-cart-report-is-incomplete) invalidated the cart report while the greeting had no report. Both checkers skipped those eight examples and still showed the missed tour seat. They agreed on 96 groups in all six rule orders using copies of saved reports.

On base `91a404d`, [the shop example](spec/README.md#check-three-shop-rules) checks price lookup, discounts and cart totals in one command. Each check keeps its own example IDs. Repeating `--also` extends the existing summary up to eight files. A ninth file fails before the checker opens any files. A passing report cannot hide another rule’s invalid or missing measurements.

The native checker and the reference agreed on the three rules. The full example passed all eight cases. Omitting the discount report left two skipped and six passing. The two website reports still produced the same output as before. The checker cannot show whether the app passes the right value between rules. Keep a separate checkout test for that.

From `2100750`, [replaying a folder of website measurements](spec/README.md#replay-reports-across-all-five-website-rules) passed eight cart and greeting examples and listed eleven skipped. Adding the restaurant reports passed all 19 with native results and again with WASI. The helper compares both checkers’ summaries and exit codes before displaying passes. A stale cart report left a separate build failure visible. These local checks cannot verify a real account or authorize a build.

From `5335921`, [the cart comparison](spec/README.md#compare-the-browser-and-offline-carts) matched all four totals from a local Chromium form and the offline runner. Both checkers caught a shared wrong total in altered copies. A stale price skipped all four cases on its side and left the other result visible. Saved reports cannot establish that the live site works.

## Show the incorrect shopping list position

[The new diagnostic](https://github.com/blastoinc/blasto/pull/161) points to the bad argument in text and JSON. It explains that only text slices accept negative positions. It leaves the choice of items to the developer. Native, WASI, browser and local Worker builds rejected the same three invalid examples without writing an artifact. Compound expressions can still receive a general error.

## Replay measurements from the site tests

At base `dd04fc3`, the [reference checker](https://github.com/blastoinc/blasto/pull/159) and the native checker agreed on all 32 selections of matching reports for the five website rules. They also agreed on 25 groups that mixed outcomes. Supplying just the cart and greeting leaves the other eleven examples skipped. The full set of 19 used synthetic data. Grouped errors omit stale prices and invalid example names.

The new command checked four fresh cart totals and four greeting responses offline. Both checkers matched all eight measurements. Tests also rejected changed answers, swapped reports, an existing folder and a link back to public assets. The browser test uses the local WebAssembly host. No request reached Cloudflare.

## Separate staff assignments from riders

Four guests have two guides. If one guide meets them at the museum, the bus needs five seats. [The Blasto program](spec/website/tour-riders.blasto) passes only the guides riding to the same function that builds the homepage. The offline checks use the separate draft from [PR #178](https://github.com/blastoinc/blasto/pull/178). The original trip reports keep their existing inputs.

Both native and WASI returned 4, 5 and 6 for zero, one and two guides riding. A separate trip with two guests and one guide returned 3. Missing and malformed rider counts stopped before printing a total. When two guides ride but only one is assigned, the program asks the operator to check the numbers. The app enforces that relationship. The draft checks each field separately.

From `cfc156b`, [the return trip](spec/README.md#check-the-return-trip) needs six seats after a five-seat outward trip. Python and both Blasto builds matched all three cases. Reusing five seats failed only the return case. Copying the rider count too made the whole report invalid. A separate failure stayed visible in the grouped summary without revealing either count. The examples check each trip separately and leave future rider counts to the operator.

From `f502fc6`, [an unknown return count](spec/README.md#when-the-return-count-is-unknown) stopped Python without a report. Zero guides still meant four seats. For a saved report with a missing count, both checkers now name the input and example in individual checks and comparisons. The group skipped that report and still named the other target’s failed example. The operator still decides who rides.

## Save the tour counts alongside the cart

In the [two-cart exercise](spec/README.md#check-two-carts-alongside-the-greeting-and-both-tours), both reports say `blasto-browser`. Their positions show which cart charged for a free item and which charged for an empty basket. The native and reference checkers already kept both results separate. New tests check the order, a stale input and the difference between skipping one report and hiding an unreliable comparison. The reports alone cannot prove which browser ran a test.

In the [four-report exercise](spec/README.md#find-mistakes-in-all-four-reports), the cart, greeting and two tour builds all make mistakes. Checking the reports together preserves all five failures across 14 examples. A native report supplied for WASI leaves three bookings unchecked and keeps the other failures visible. On `df608a2`, the reference and native checks agreed. Replaying a saved report cannot establish when the program ran.

[A missing greeting report](spec/README.md#check-both-builds-when-the-greeting-report-is-missing) leaves four checks skipped. Both builds still flag the booking where the guide has no seat. The group shows eight passes and two failures. The separate comparison tells whether the two wrong counts match. Regression tests cover the grouped and individual results without printing the counts. The commands and their exit codes stay the same.

Three guests and a guide need four seats. If both builds report three, they agree and both are wrong. [Compare the saved tour reports](spec/README.md#did-both-builds-miss-the-same-seat) with `node spec/check-website.mjs --compare-tour spec/website`. The offline check lists that booking under `sameFailure`. If one reports two and the other three, the booking appears under `different`. Both checks still fail. An incomplete report prevents comparison and leaves the other build’s result visible. Tests cover reordered results and check that the summary omits the counts and file paths.

On `7673065`, [checking both builds](spec/README.md#which-build-missed-the-guide) with `--tour both` gives 14 passes on the saved reports. The cart and greeting each run once. A changed copy missed a guide on WASI. When the native report was also missing, the checker skipped its three examples and still showed the WASI failure. Both checkers agreed across all 24 rule orders. This replays examples without running the booking app.

On `a16b5e4`, the offline test matched 4, 6 and 2 seats on both native and WASI. The two summaries share the same eight cart and greeting results. The [folder checker in PR #174](https://github.com/blastoinc/blasto/pull/174) replayed all 11 examples for each target. A wrong count failed with exit 4 and a swapped target with exit 1. Neither left a saved folder. These checks cover three trips where all the listed guides ride.

## Tell a missing count from zero

Starting from `f502fc6`, the ride home needs four seats when neither guide rides. Both builds rejected a missing, blank, negative, fractional, oversized or nonnumeric count before printing any total. The combined test removes just the count from a copy of the native results. Spec skips that report even though its four-seat answer still matches. The complete Python and WASI results stay intact. Each trip runs separately.

## Save the restaurant results alongside the cart

The offline site test now keeps the same six restaurant reports it checks before cleanup. Starting on `2100750`, replay with [the folder checker](https://github.com/blastoinc/blasto/pull/164) matched 19 examples for each choice of restaurant target. A changed WASI confirmation and a swapped target both prevented a save. The default still produces only the cart and greeting.

In a separate offline check with local Chromium 156 and Playwright 1.62.1, the homepage ran its prebuilt cart in four fresh workers at each width. At 1280 and 390 pixels the form displayed the same four totals as the saved report, in order ($15, $0, $0 and $28). This checked the local page and its worker policy. It does not measure live Cloudflare availability or cover other browsers.

## Change a cart price during a calculation

From `5335921`, the local browser test held the first worker until the price changed. The first answer was 15 and stayed hidden. The next run showed 21. A copy that displayed the late answer failed. A second copy that timed out also failed. Neither saved a report.

With Chromium 156 and Playwright 1.62.1, the four totals at 1280 and 390 pixels matched the local runner. Both checkers in [the comparison](https://github.com/blastoinc/blasto/pull/169) agreed. Only the cart examples are saved. The edit check is a separate browser test. The site code and build dependencies are unchanged.

## Check two website rules together

The [source preview](spec/README.md#check-both-website-rules-together) first added `--also` to the native checker for two single-call specs. The cart and greeting files validated with all eight examples skipped. Both sample reports passed all eight. With only the matching cart report, four passed and four stayed skipped (exit 2). Invalid reports earned no passes and the other check still ran.

The Spec run on Linux passed 14 CLI tests, 42 tests with the native checker and 37 with the Node reference checker. The paired and separate checks agreed on failures in both orders. The website tests still measure each program separately. Replaying fresh measurements together is the next step.

## One rule is enough to start

The homepage and README now lead from the three projects to trying or installing Blasto. Removed the side-by-side comparison, its navigation links and table styles. The [technical guide](docs/language/fix.md#check-the-cart-with-rattle) retains the proof example. The site tests check homepage links, compare native and WASI output and keep checking that the guide links to the verification workflow.

The homepage, README and [32-second film](https://blasto.dev/blasto.mp4) tell one story. An assistant asks what you mean, a spec records answers as tests, and the language builds an app you can change and check again. The language is available today. The assistant and Spec are optional prototypes. The [plan](PLAN.md#three-independent-projects) keeps app-wide checks separate from the small examples we can verify now.

The film uses original instrumental music and on-screen text. The homepage offers a description and GitHub has a silent preview, a reduced-motion poster and a [text version](GOALS.md#the-film-in-words). The [class example](GOALS.md#three-projects-one-class) with Undo remains in the guide. The separate five-step repair walkthrough still shows who reviews the proposed fix.

The [website spec](spec/website/) records four browser cart totals in whole dollars and four HTTP response codes. The site tests use fixed calls. They always compare the results locally. With [Spec](https://github.com/blastoinc/blasto/pull/137) present, the build also checks two fresh reports. The offline replay saves the two reports in a fresh local folder only after both tests and the combined check pass. The eight results describe the local builds. They cannot establish live availability or prove which build produced a saved file.

The first combined Linux run paired Spec `6629f39` and Blasto `1fe67ff` with the AI branch. All 62 Spec and measurement tests passed. The joint guide ran 64 programs on native and WASI, including the language branch’s additions. On AI alone, 56 programs matched. Chromium checked six widths from 320 to 1440 pixels, the four cart results, keyboard controls, video playback and seeking. No deployment or package changes were made.

## Which question should the teacher see?

In the [separate offline evaluation](ai/README.md#when-should-the-assistant-stay-quiet) on 12 new synthetic tasks, the first valid suggestion matched one expectation. Local review matched ten, including all six cases where staying quiet was best. It missed one last-seat reminder and asked about a full discount before rounding once. The three prompts took 463 to 509 UTF-8 bytes. These results measure local selection of saved replies. They cannot establish how well a live model would perform.

The [offline review](ai/README.md) selects at most one question from saved replies. A full class takes priority over an empty one. A covered ID, covered inputs or a deferral suppresses the suggestion. The assistant validates the whole batch first. Rules, results and deferrals stay out of the prompt. A short description could still contain an answer. The preview requires the exact class, shop or catalog purpose and builds the prompt from the matching built-in description and limits. The revision still needs independent review.

On [12 synthetic tasks](ai/evaluate.mjs), taking the first valid suggestion matched 4. Reviewing the suggestions matched 10 before we added questions about fractions of a cent and 11 afterward. The assistant asked six requested questions and stayed quiet on five tasks. It missed a [last-seat reminder](ai/QUESTIONS.md). Three invalid replies were rejected separately. These examples guided development. We still need independent tasks and feedback from people.

The [combined check](docs/handoffs/README.md#local-question-review) tried a temporary calculation that counts pairs. It gave four seats left after two arrivals. Blasto Spec flagged that case on native and WASI. The original program gave three and passed. The [local explanation](ai/README.md#explain-what-the-app-did) showed which case improved. Reversing the reports showed a new mismatch and exit 4. Swapped row order made no difference. A stale input in the second report withheld both. The fifth arrival remains open even though the app already says **Class full**.

The [Spec preview](https://github.com/blastoinc/blasto/pull/137) also checked seven Python measurements against the class, shop and cart. Reusing a report after changing two guests to three failed even with the same example ID and answer. So did changing a limit, a unit or the target. The same checks passed for all 11 Blasto combinations for those three apps. The version 1 reports still need a separate input mapping check.

The [Blasto preview](https://github.com/blastoinc/blasto/pull/138) built both versions of the class page from the same source as the Worker. Its browser tests passed in the combined checkout. The class uses `export function`, available only in that preview.

The [draft command](ai/define.mjs) turned two sample decisions into the same cases as Spec. It preserved both when adding one guest. IDs, inputs and expected counts matched the independent [candidate specification](https://github.com/blastoinc/blasto/blob/ba82b37b57af0f4d3782d2a724d49bc519a295b4/spec/room-candidate.json). Wording can differ. AI skipped the new case and still asked about five. Spec required review and the Blasto runner refused the candidate. The [homepage](https://blasto.dev/blasto/) lets the teacher preview any of six possible counts without saving a decision.

The [version 3 catalog check](ai/check-catalog.mjs) matched all three lookups on Python and the four Blasto targets. Swapping a free item with a missing price failed two cases. Substituting zero for missing failed one. A failed run produced no report. AI asked about an item only after removing it from a temporary copy.

The [inspection command](ai/inspect.mjs) checks exact coverage along with the report. Reordered cases passed. Changed IDs, missing rows and swapped inputs stopped inspection. A mismatch showed the observations and held back new questions. The [shop rehearsal](ai/check-shop.mjs) added half of 100 cents in a separate candidate. Python measured 50 cents. A simulated result of 51 cents failed that example and the two pricing questions stayed open. Both the class and shop candidates still required independent review.

For [Spec’s migration exercise](https://github.com/blastoinc/blasto/blob/bb333bf8f6b07a632aebc7692d925f05a7e6dd86/spec/README.md#check-a-migration), the in-memory SQLite history matched Python and the four Blasto targets. A copy with the old 200-cent price for the free item failed all five comparisons. This checks the latest catalog price only. How to display an earlier receipt remains open.

The [step explanations](ai/steps.mjs) show the expected and reported values after each action. In offline Chromium a temporary class page ignored Undo. Only morning step 3 failed. Reset restored the correct count. A cart report lost two free samples while the total stayed at zero. The [sequence tests](ai/test-steps.mjs) caught both kinds of mismatch and rejected changes to the starting values, action order, quantities and units. Whether an accidental refresh should clear the count remains [open](ai/QUESTIONS.md).

Offline AI tests, 37 Spec tests and 22 measurement tests passed. The local Worker, three demos, 16 chapters and 56 documented programs passed their checks. We tried the class with a keyboard at widths from 320 to 1600 pixels. The combined language guide included 58 programs. These fixtures give no evidence about live model quality. No models, packages or live services changed.

## First three-project exercise

The [assistant prototype](ai/) asks what happens when a class fills up. It validates one saved suggestion and uses a fixed question template. The draft has no expected answer and no approval mechanism. The [integration check](docs/handoffs/README.md) compares program results and checks the new question separately. The language and Spec files are in independent PRs. The shop case remains a regression test. No model call, package or live service changes.

**[Blasto 0.5.0](README.md#get-blasto)** is available through [GitHub downloads](https://github.com/blastoinc/blasto/releases/tag/v0.5.0), [npm](https://www.npmjs.com/package/blasto/v/0.5.0), [crates.io](https://crates.io/crates/blasto/0.5.0), the [project Homebrew tap](Formula/blasto.rb) and [Docker Hub](https://hub.docker.com/r/blastoinc/blasto/tags). Microsoft reviews WinGet separately.

## Source preview after 0.5.0

[Pick a snack](examples/pick-snack.blasto) checks the first affordable item and the case where nothing qualifies. A missing `.find()` handler gets a [local hint](docs/ERROR_HELP.md#missing-match) in the terminal and JSON. No automatic fix can choose the right fallback for the user.

- `some`, `every` and `find` reuse typed callbacks and the shared loop budget. Searches stop as soon as the answer is known and never build a filtered list. The guard checks the last lookup in a chain. Earlier reads keep their usual checks.
- `.toString()` uses the same bounded text writer as interpolation. It accepts integers, booleans and strings. Mixed addition stays a type error. These changes address familiar coding patterns. Their effect on model scores is unmeasured.
- The [library checks](tests/functions.mjs) cover empty lists, short-circuiting, first matches, lazy fallbacks, loop limits and integer bounds. Check [syntax v2](verification/syntax/) on Linux and WASI, including invalid inputs. Keep the repair parser restricted to its existing arithmetic expressions.

[Reuse a named function](docs/language/syntax.md#reuse-a-helper-on-a-list) in `map`, `filter`, `some`, `every`, `find` and `reduce`. The compiler checks the name and parameter count, borrows record arguments and lets Rust check the item types. A local name cannot silently select an unrelated helper. [The checks](tests/named_callbacks.rs) distinguish tests that mention the helper from actual calls, including searches that stop early. Functions remain static and the allowed repair expressions stay the same.

## Blasto 0.5.0

This is a breaking change. A file still ends in `.blasto`, but programs written for 0.4.0 need to be rewritten. Check the CLI version before using examples or asking a model to write code. The compiler and package versions come from Cargo. The dependency versions stay the same.

The [release rehearsal](https://github.com/blastoinc/blasto/actions/runs/50581884926) passed on the [reviewed commit](https://github.com/blastoinc/blasto/commit/3e915890e5abcd59be2876e6ba1c28b69d8065eb). The ticket program printed 15 for 5 and 3 on Linux and WASI. Both packaged examples also ran on both targets. The syntax suite passed 14 positive cases and 26 expected rejections. We verified all four GitHub download checksums, the published Linux CLI, npm and Cargo installs, both Docker architectures and the Homebrew tap. The [WinGet check](https://github.com/blastoinc/blasto/actions/runs/50585165641) deferred 0.5.0 while Microsoft reviews the [initial submission](https://github.com/microsoft/winget-pkgs/pull/511276). Once Microsoft resolves it, check the catalog and rerun just the WinGet channel for 0.5.0.

## Read the last shopping item

An empty shopping list made `names.length - 1` overflow before a fallback could run. In the [source preview after 0.5.0](docs/language/syntax.md#read-the-last-shopping-item), `names.at(-1) ?? "Empty"` gives Tea or Empty. Each read requires a fallback or an `if` binding with `else`. Brackets and list slices keep their unsigned positions.

[Native and WASI checks](tests/functions.mjs) covered both signed limits, saved rows, zero, false and empty text. A malformed row still fails validation. [Browser and local Worker checks](tests/browser.mjs) covered all four valid preview sizes and recovery after bad input.

The [source preview](docs/language/syntax.md#read-the-last-shopping-item) now points to the minus sign if `names.length - 1` overflows. Native and WASI command-line programs show the function, line and column without printing paths or inputs. The compiler keeps Rust’s checked subtraction and maps its failure back to the operator. The [tests](tests/functions.mjs) distinguish two subtractions on one line and preserve earlier list and input errors.

## Locate a delivery that overflows the total

In the [inventory example](docs/language/syntax.md#ignore-a-negative-delivery), a delivery can fit in the input type and still make the total too large. The source preview points to the `+` in `stock + count` on native and WASI. The [checks](tests/functions.mjs) distinguish two deliveries on the same line in an imported helper, with and without a text label. Oversized strings, compound updates, other operators, web hosts and test reports keep their existing diagnostics. A WASI host may add a trap trace.

## Find the first removal from an empty basket

With [two apples](docs/language/syntax.md#take-apples-out-of-a-basket), removing two leaves zero. With one apple, the second removal fails. The source preview now records the position of `--` the same way it records `++`. Native and WASI report the failing operator in the Blasto helper. The [regression tests](tests/functions.mjs) cover both spellings, an imported helper, invalid input and a signed loop that reaches its minimum. A break skips the update. A continue still runs it.

## Find the apple that takes the count over its limit

The [basket example](docs/language/syntax.md#count-apples-one-at-a-time) adds two apples, one at a time. The source preview reports the exact `++` that would take the count past 255. The parser saves the position before consuming a prefix or after reading the name for a postfix. Both forms keep the same checked addition. [Native and WASI tests](tests/functions.mjs) cover an imported file with Windows line endings, missing input and a loop that reaches its update through `continue`. Web hosts and `--` keep their existing diagnostics.

## Find the delivery that exceeds the limit

A counter can hold 255 apples. The [two deliveries](docs/language/syntax.md#count-apples-after-two-deliveries) show which one brings it to 256. Native and WASI command-line builds now point to the failing `+=`, even when the program also joins text. A failing `+` on the right keeps its own location. The source preview keeps the same checked arithmetic. Browser and Worker calls have their own error handling.

## Find the sale that exceeds the stock

A shop can sell its last apple. The [stock example](docs/language/syntax.md#count-the-apples-still-in-stock) stops at the first sale that would leave a negative count. The source preview now points to the morning or evening `-=` in the Blasto helper. Native and WASI tests cover both sales, missing arguments and the difference between a failed update and a failed subtraction on its right. The arithmetic and web behavior stay the same.

## Find the minus sign that failed

[Undoing a sale](docs/language/syntax.md#undo-a-sale) of 128 apples would add back more than an `i8` can hold. In the source preview, native and WASI command-line programs point to the minus sign in `-change`. The compiler marks computed negations and preserves signed literals for type inference. The [tests](tests/functions.mjs) distinguish two negations and a subtraction on one line. The [cart checker](verification/rattle/check.py) pins the full updated hook. Both release rebuilds and the Linux instruction check passed. Browser and Worker Wasm for the example matched the base builds byte for byte.

## Find the stock change that is too large to measure

A [sale and a delivery](docs/language/syntax.md#measure-a-stock-change) can move the same number of apples. In the source preview, native and WASI command-line programs now point to `Math.abs` if the size of a loss exceeds the `i64` limit. The compiler records the call site and keeps the same checked calculation. [Tests](tests/functions.mjs) distinguish nested calls from failures in their arguments. The [cart checker](verification/rattle/check.py) pins the updated panic hook. Both release rebuilds and the Linux instruction check passed. Browser and Worker Wasm and the failing test reports matched the base builds.

## Find a reversed stock limit

[Six apples arrive](docs/language/syntax.md#limit-a-stock-change) and four fit on the shelf. In the source preview, a negative shelf limit now points to `Math.clamp` in the Blasto helper. The CLI forwards the call location to the existing bounds check. [Native and WASI tests](tests/functions.mjs) distinguish two nested calls from earlier errors in their arguments. The [cart checker](verification/rattle/check.py) pins the updated panic hook. Both release rebuilds and the Linux instruction check passed. Browser and Worker Wasm and failing test reports matched the base builds.

## Find a count that will not fit on a label

A [stock label](docs/language/syntax.md#print-a-stock-label) accepts 255 apples. For 256, the source preview now points to `u8(count)` in the Blasto helper. Strict command-line conversions mark the call and discard the conversion error before reporting its location. A guarded conversion can still choose `else`. [Native and WASI tests](tests/functions.mjs) cover both paths, earlier argument failures and invalid input. The [cart checker](verification/rattle/check.py) pins the updated hook. Both release rebuilds and the Linux instruction check passed. Browser and Worker Wasm and failing test reports matched PR #228.

## Find the missing box

The second [box](docs/language/syntax.md#pick-a-box) holds eight apples. There is no third box. In the source preview, native and WASI command-line programs point to the opening bracket of the failed read. The compiler marks only strict reads and keeps the existing bounds check. [Tests](tests/functions.mjs) distinguish nested reads, earlier arithmetic errors, a missing item and a present zero. The [cart checker](verification/rattle/check.py) pins the updated panic hook. Both release rebuilds and the Linux instruction check passed. Browser and Worker bundles and failing test reports matched the previous build.

## Find the missing letter

Ask for the sixth [letter in Apple](docs/language/syntax.md#read-a-letter-from-a-label) and the source preview points to `charAt` in the Blasto helper. A missing box still points to the opening bracket. The CLI marks only strict character reads and reports the location without the input. [Native and WASI tests](tests/functions.mjs) distinguish two calls on one line and cover earlier failures, Unicode, guards and `??`. The [cart checker](verification/rattle/check.py) pins the updated hook. Both release rebuilds and the Linux instruction check passed. Browser and Worker bundles and failing test reports matched the base.

## Find the label that cannot be shortened

The last two letters of [Café](docs/language/syntax.md#shorten-a-label) are `fé`. In the source preview, a negative start or count points to `substr` in the Blasto helper. The CLI forwards the call location to the existing check and keeps inputs out of the message. [Native and WASI tests](tests/functions.mjs) distinguish two calls on one line, earlier errors and valid negative positions in `slice`. The [cart checker](verification/rattle/check.py) pins the updated hook. Both release rebuilds and the Linux instruction check passed. Browser and Worker bundles and failing test reports matched the base.

## Find the split that failed

The [fruit list](docs/language/syntax.md#count-fruit-names) has two names. The source preview points to `split` in the Blasto helper when the separator is empty or the list exceeds 1,024 parts. The CLI reports only the fixed message, function and location. [Native and WASI tests](tests/functions.mjs) distinguish two calls on one line, earlier failures and a guarded fallback. The [cart checker](verification/rattle/check.py) pins the updated hook. Both targets’ release rebuilds and the Linux instruction check passed. Browser and Worker bundles and test reports matched the base.

## Find a negative box count

The [box label](docs/language/syntax.md#label-the-boxes) shows one apple per box. In the source preview, a negative count now points to `repeat` in the Blasto helper. The CLI keeps inputs private and preserves the 1 MiB limit. [Native and WASI tests](tests/functions.mjs) distinguish two calls on one line and earlier failures in the label or count. The [cart checker](verification/rattle/check.py) pins the updated hook. Both release rebuilds and the Linux instruction check passed. Browser and Worker bundles and test reports matched the base.

## Locate a stock change that cannot be reversed

Reversing [a loss of six apples](docs/language/syntax.md#reverse-a-stock-change) gives three back to each of two shops. On native and WASI, reversing a loss of 128 at one shop now points to the `/=` that would exceed the `i8` limit. The command-line hook recognizes Rust’s division overflow message at a mapped operator. The [tests](tests/functions.mjs) distinguish `/` from `/=`, a zero divisor and invalid input. The [cart check](verification/rattle/check.py) pins the updated hook. Its native and WASI rebuilds and the Linux instruction check passed. Arithmetic, web modules and test reports keep their existing behavior.

## Locate a signed remainder overflow

[Two shops](docs/language/syntax.md#count-loose-apples-at-two-shops) count changes in loose apples. The source preview now reports which shop used the smallest signed value with a divisor of −1. The CLI maps Rust’s remainder overflow message to the existing `%` or `%=` location. [Native and WASI tests](tests/functions.mjs) check both operators in an imported helper and a loop update, including a skipped update and a zero divisor. The [cart checker](verification/rattle/check.py) pins the full updated hook. Both release rebuilds and the Linux instruction check passed. The arithmetic and test reports stay the same. Browser and Worker Wasm for the example matched the base builds byte for byte.

## Locate a zero divisor

In the [packing example](docs/language/syntax.md#find-the-division-that-failed), a bag size of zero stops at the first `/` and a crate size of zero stops at the second. The source preview maps each division to a separate generated line and keeps Rust’s checked arithmetic. [Native and WASI tests](tests/functions.mjs) check both columns, evaluation order and missing or invalid arguments.

The [leftovers example](docs/language/syntax.md#find-the-pack-size-that-failed) uses the same approach for `%`. The CLI maps Rust’s remainder-by-zero panic to the operator that used the zero pack size. The tests check both positions in an imported helper and confirm that argument validation runs first. A WASI host can add a trap trace. Web hosts and test reports keep their existing diagnostics.

When a pack size is zero, [the apple counter](docs/language/syntax.md#count-the-apples-left-over) now points to the `%=` that used it. Native and WASI identified the first update on line 3 and the second on line 4. In a loop with `n %= a % b`, a zero `b` points to the inner `%`. If the inner calculation succeeds and returns zero, the error points to `%=`.

On `7673065`, [the running count](docs/language/syntax.md#count-full-bags-and-crates) points to the `/=` that divides by zero. On native and WASI, a zero bag size fails on line 3 and a zero crate size fails on line 4. A division on the right still points to its own `/` if it fails first. Tests cover an imported helper and a counted loop. Browser and Worker checks preserved the existing errors and accepted the next valid calculation.

## Locate an overflowing multiplication

On `bf80022`, [the running count](docs/language/syntax.md#follow-a-running-count) now points to the `*=` that overflowed. Statements and counted loops share the source mapping. The [native and WASI tests](tests/functions.mjs) distinguish a failure in the update from a failure in the product on its right. The browser and local Worker still handled the next valid request after an overflow.

In the [apple count](docs/language/syntax.md#find-the-multiplication-that-overflowed), the bag count can fit even when the apple count is too large. The source preview points to the first or second `*` on native and WASI. The [cart check](verification/rattle/check.py) verifies the updated Rust output and error location. The [Linux instruction check](verification/rattle/machine.py) also checks the new panic hook setup. The arithmetic model is unchanged.

## Read one JSON object in the source preview after 0.5.0

The [ticket reader](examples/read-ticket.blasto) uses the declared interface to check the input. The existing record decoder handles both a single object and an object inside an array. A guarded read exposes either a complete object or a failure branch. Errors can name a field declared in the program. They omit input values and unknown field names.

[Decoder tests](tests/decode.mjs) compare native, WASI and browser results for reordered fields, escaped duplicate names, wrong types, invalid ranges, missing fields and a second JSON value. Direct reader tests count UTF-8 bytes at and just above the 1 MiB limit. Only flat interfaces with scalar fields are supported.

## One calculation for the browser and server

**Source preview.** The [class counter](examples/check-in/) builds both versions from the same file. `export` marks each public helper and interface. The compiler checks the whole file, then links the selected public declarations and runtime for the page. The browser checks the selected route’s limit in JavaScript and WebAssembly. A plain call inside Blasto still uses the parameter type. Keep private decisions on the server.

On Linux with Rust 1.88 and Node 24, native, WASI, local Worker and browser results agreed for all six counts. The browser tests checked private text in debug and release artifacts, mismatched limits, and valid calls after errors. The syntax suite passed 15 programs and 31 rejections. The guide checks ran 57 programs. That exercise covered one file at a time. The market example below adds local imports.

The [measurement runner](tests/contract/README.md#measure-the-inputs-as-well-as-the-answer) adds per-target reports while preserving the original results. The class and shop matched on four targets, the migration cart on three. Changing a count without changing the example ID rejected the earlier report. A fresh run exposed the stale answer. This exercise used Spec `4b3df1c` and AI `2261ea3` locally. Version 1 and 2 remain integer-only.

**Source preview.** In [a price history](examples/catalog/), `findLast` reads the newest change first. The four local builds agreed on 500 cents, a free item and an unknown item. A backward search uses one iterator and reserves the same loop budget as a full scan. Native and WASI tests cover a malformed record, empty lists, a skipped division by zero, a failing predicate and a fallback that would fail if evaluated. A bare search gets a local hint. The author chooses how to handle absence.

After `find` or `findLast` the compiler now points directly at unsupported `?.` and explains the checked `if` binding. It leaves the fallback to the author. The [regression test](tests/find_last.rs) checks the file and Unicode column and confirms that the source stays unchanged. The corrected example returns a zero price for the free item and “No price” for a miss. The syntax suite matched 28 programs on native and WASI and rejected all 56 invalid examples.

The source build also points to `?.` in `prices[0]?.cents`. [Local help](docs/ERROR_HELP.md#missing-item) shows how to check the position before reading a field. The [syntax cases](verification/syntax/v2.json) distinguished a price of zero, an empty list and a malformed record on native and WASI. A plain index still checks bounds at runtime.

A route maximum by itself allowed item zero through. The [new range check](docs/language/web.md#limit-a-get-input) rejects it before running the lookup. The Worker, local server and CGI return HTTP 400 for 0 and 4. The browser throws a range error. Both WebAssembly modules also rejected invalid IDs without JavaScript. Ordinary Blasto calls use the declared types. OpenAPI, route metadata and the browser build use the same limits.

The [version 3 experiment](tests/contract/README.md#tell-a-free-item-from-an-unknown-price) matched three catalog examples on each of the four Blasto targets with Spec `a6c8c4a`. Swapping free and missing failed both examples. A failed last call left no partial report. The combined checks with AI `a2331d5` still covered the 11 earlier combinations. An unavailable service remains an open question. Follow-up checks cover method calls on locals named `html` or `JSON` and reject a trailing carriage return in a measured price on all four targets.

## Share the market calculation

**Source preview after 0.5.0.** [Three bags of apples](examples/market/) cost 375 cents. The entry file imports the order type and calculation by name. The loader reads only explicit paths below the importing folder. Each file has its own parser boundary and source positions. A shared file is read once per program. The first implementation let an unfinished line of documentation attach to another file. A regression now checks those comments stay separate.

All six valid orders agreed across native Linux, WASI, local Worker and browser builds. Zero and seven were rejected. A separate collection message stayed out of the browser artifacts. Use `map` to follow imports and callers, and `doc --affected` to see the affected tests. Keep the entry file in charge of routes and tests. Names are still unique across a program. Repair and reading prompts still require a single file.

The compiler can point to a missing import even after an emoji and a quoted copy of the same name. A private record initially influenced field suggestions. Only visible records now participate. The [module tests](tests/modules.rs) also check a typed JSON order, a missing import for its type and a named search predicate. Debug and release browser builds ran the imported predicate on decoded records, distinguished missing from zero and recovered from malformed data.

The [measurement run](benchmarks/market/) timed the four release builds separately from running orders. The native process took a median 1.11 ms from start to exit on the shared Linux machine. A loaded browser adapter in Node took 0.044 ms per call and the local Worker adapter took 0.206 ms including the request and JSON response. Neither includes a network round trip. Use each row as a local baseline with the same host and inputs.

Windows Clippy flagged three 128-byte error results after we added paths to diagnostics. Storing each optional path as a boxed path preserves file and line information without carrying spare buffer capacity through the CLI.

[Saved orders](examples/market/README.md#add-up-saved-orders) uses the same typed calculation in another command. It checks every nonblank line before printing the total. The native and WASI checks included two maximum subtotals, a bad row in the middle and the list length limit. No failed input printed a partial total. The example keeps the existing bounded input and split limits.

## Reading and writing several lines of output

The [multiline comparison](benchmarks/open-model/lines/) uses the source compiler and the current [evaluation guides](benchmarks/open-model/evaluation/). Its 24 reading and 12 writing references keep their earlier inputs and outputs. The map, reference checks, requests and 177 practice prompts have fresh fingerprints. The [recipes](benchmarks/open-model/RECIPES.md) keep model calls manual and separate from checking handwritten programs. We checked 84 fixed inputs and 60 replacement inputs with seed 42 on native Linux and WASI. All four historical reports rebuilt byte for byte. The archived results below use the earlier syntax. The new prompts and adapter still need a separate model trial.

## TypeScript-style Blasto is the only source language

Write a `.blasto` file with familiar TypeScript-style functions, objects, arrays and methods. The compiler is written in Rust. It checks the source, emits safe Rust and uses the Rust compiler to build native code or WebAssembly. No JavaScript is generated from the program for execution. Host tools still use JavaScript for browser integration, model connections and running WASI tests.

The language changed in 0.5.0. [Build from this checkout](README.md#install-from-source) and [try the ticket example](docs/language/).

### Design and review

- [PR #117](https://github.com/blastoinc/blasto/pull/117) showed the value of familiar syntax and methods. Its experiment used a TypeScript parser and a second frontend. This branch implements its useful patterns inside the existing Rust recursive descent parser. There is one checked compilation path, with no syntax flag or fallback.
- [Syntax and tests](verification/syntax/) cover typed declarations, interfaces, object literals, typed arrays, conditionals, early returns, counted loops, iteration, checked indexing, text and exact output. Integer types remain precise, including `u64` and `i64`. Overflow stops execution. Integers and strings never implicitly convert to one another.
- This is a deliberately bounded language. Use explicit function signatures, flat objects and array callbacks that return one expression. String indexing counts Unicode scalar values. Reading a missing element stops the program unless the code handles the missing value. [See examples and limits](docs/language/syntax.md).
- The [agent guides](src/agent/) and diagnostics use the same grammar as the compiler. A model can return a whole function for a supported repair. The tool checks the requested identity, revision and scope, then tests the permitted expression on a copy. Tests can miss a mistake. Keep sensitive edits and deployment under human control.
- Review caught two more cases. A call like `menu.push(3)` can reach a namespace helper before a local array named `menu` comes into scope. A guarded split can now start from trimmed text, an array item or an object field. The native and WASI tests check both cases.

### What we measured

- The exact `total(5, 3)` example printed `15` on Linux and WASI. We ran the reference examples, command tests, generated HTML, local HTTP routes, browser and Worker demos, PHP parity, replay and simulated repair checks. The npm smoke test also rejects earlier source syntax.
- [Training](benchmarks/open-model/training-v2/) stays separate from [evaluation](benchmarks/open-model/evaluation/). The initial migration tested 516 training programs with 1,322 inputs and 600 reference programs with 1,931 inputs per target. Fixing a counted loop required using the initial ticket count throughout. Rechecking against the original outputs caught the difference. We preserved the earlier study records for offline audits.
- In a [new paired study](benchmarks/open-model/typescript/) with three local model families and two sizes each, both languages got 11 of 48 reading questions right. Blasto passed 30 of 48 static writing checks initially and 37 on replay after two text changes. The same 13 programs passed behavior tests both times. TypeScript passed 47 static checks and 46 full signatures. We never executed TypeScript answers. One of 11 successful Blasto repairs failed an extra boundary check. Keep the frozen result separate from the 10 that survived the added checks.
- On the earlier PR #117 data, the Rust frontend checked three extra writing responses and matched the previous 11 working programs out of 192. The extra three had the wrong signatures. The new questions became development data once we studied the answers. Assess the next guide or compiler change on fresh questions before claiming a gain.

In a follow-up with the same six models, showing one separate failing example helped three repairs and hurt one. Verified repairs went from 8 to 10 out of 36, at a 19% increase in prompt tokens. These tasks were already known, so the follow-up warrants a fresh test before changing defaults.

### Review checks

[PR #129](https://github.com/blastoinc/blasto/pull/129) identified three cases to keep covered. An object can have its own `length` field. An expected test result can use a conditional expression. Spaces and tabs after a documentation test must never hide a failure. We verified all three on native Linux and WASI, including a deliberate failure reported on the second comment line. A separate scope check also ensures a local string’s method takes precedence over a similarly named namespace helper.

The [training input check](benchmarks/open-model/training-v2/README.md#check-the-pilot-adapter-inputs) used the cached Qwen tokenizer and all four pilot datasets. The 576 focused reading pairs now fit their 320-token limit, with answers intact. The remaining 208 pairs still fit 256 tokens. No adapter was trained.

### Can an assistant find the right file and fix it?

[Three project recipes](benchmarks/open-model/project-tasks/) use 1, 4 and 12 files. The current projects and build references use TypeScript-style Blasto, the current four-example guide and regenerated maps. A repair must keep the signature and supply one return expression. The scorer preserves the original function header, tests and surrounding source. Schema 2 keeps new collections separate from the earlier study.

Owner-only workflows collect and score separately. Use `direct` to skip lookup. The report distinguishes mentioning a filename from selecting it. Weekly checks replay trusted references without a model. The fixed suite has 50 build and 47 repair cases. Each seed adds eight cases to each of six tasks. Reuse the seed for a fair comparison. Docker execution in Actions needs confirmation after merge. The [quiet decision review](BRAINSTORM.md#quiet-checks-for-decisions-a-test-might-miss) remains an idea.

All 17 original programs, three read outputs, three build references and three intended fixes passed the isolated controls on Linux and WASI. Each original bug failed an independent case. Seed 0 covered 97 build and repair cases and seed 42 covered 145. Saved and live map listings matched. The 60 project tests include a fix for valid single-quoted messages that previously failed the repair scorer. The 35 compact tests, three workflow lint checks and 55 documented programs passed before integration. The updated guide rendered at phone and desktop widths. We made no model calls for this port. New model results are still needed.

### Practice with 880 TypeScript-style programs

The [training archive](benchmarks/open-model/training-v2/) started with 508 programs and 1,272 input cases. The [first teacher batch](https://github.com/blastoinc/blasto/pull/120) saved eight more. The [next run](https://github.com/blastoinc/blasto/actions/runs/50553823194) found no remaining lessons. It stopped before a paid call.

We added 44 programs ranging from short helpers to four apps of 93–96 nonblank lines, and 320 combinations of 20 calculations with 16 independent follow-up steps. We ported the generators, practice apps, teacher checks and reading prompts to TypeScript-style Blasto. All 6,413 cases, including the 5,091 new ones, passed on both native Linux and WASI in offline sandboxes. The 880 programs have 673 distinct patterns according to the duplicate screen. We also checked [two public exercises](benchmarks/open-model/training-v2/external/) on 22 cases outside the pool.

The [practice export action](.github/workflows/practice.yml) packages the full archive and a choice of chat examples. Local checks of all four size settings produced 834 reading examples and 526 writing examples in total across the three disjoint length groups. An expanded reading export covers all 6,413 saved cases, including 39 from long projects. It overlaps the smaller reading pool. No new adapter was trained and no benchmark score is implied.

The [owner workflow](.github/workflows/training.yml) has 320 new prompts using a different set of follow-up steps. A free preview counts available lessons. A confirmed run still allows just one request for up to eight helpers. A proposal to allow four requests is deferred for separate review. The offline checks cover rejected plans, the one-request limit, provider errors, partial verification, reconstruction of the cases, duplicate programs and the draft writer. We also passed eight handwritten responses through a simulated provider and checked all 120 resulting cases on both targets. The workflow still needs a live trial after review. We made no paid request and published no website or package during this expansion.

### Earlier development notes

The sections below record previous decisions and measurements at the time of each change. Their older syntax and compatibility assumptions are superseded by the [current language guide](docs/language/).

## Earlier multiline answers and adapter checks

[Six models](benchmarks/open-model/lines/evidence/) made 1,008 predictions and file choices on the same 24 programs. Reading rose from 13/144 with the frozen public guide to 14/144 with short instructions and named inputs. Adding one worked example gained 32 answers and lost five, reaching 41/144. The example hurt two models. Restricting the output to four listed filenames took map-assisted lookup from 56 to 76/144. Filenames alone with that same restriction reached 75. Check a real repair next.

A [Qwen 0.5B adapter](benchmarks/open-model/lines/FIT.md#earlier-run) trained on 177 separate practice programs. Exact predictions rose from 1 to 4 of 24 with the public guide and 0 to 6 with the short guide. No complete writing answers passed with either guide, with or without training. Reviewing 14 compiler suggestions doubled the total that compiled from 14 to 28 of 48. Training lost two first-try builds with the public guide and gained two with the four examples. Keep the adapter optional and repeat on fresh problems.

A [follow-up with untuned Qwen 1.5B](benchmarks/open-model/lines/evidence/#does-giving-a-larger-model-the-first-line-help) produced six automatic passes out of 12 with each guide after seven reviewed edits across 36 replies. Three edits fixed a task. Checking the required helper calls left five complete programs with the public guide and four with each short version. Seed 42 confirmed those results. Supplying the first line led to one more build and no net gain in complete solutions.

[The recipes](benchmarks/open-model/RECIPES.md) separate test creation, manual model runs and review. We rebuilt 84 fixed inputs plus 60 each for seeds 40 and 42 on native Linux and WASI. We checked all 48 writing replies and their suggested copies on the fixed cases and seed 42. Saved reports rebuild offline. The new manual and scheduled workflows still need a run on GitHub after merge. Never use a public PR to start a model.

## Six local models and a manual benchmark

The [frozen study](benchmarks/open-model/compact/) saved 304 responses, including a paired reading LoRA run. Eight new questions and eight writing requests are a small sample. Naming inputs with shorter instructions improved exact reading from 3 to 5 of 48 attempts. Four examples tied the public guide at 6 of 48 complete programs. Both compiler edits built but missed the zero-lap case. We repeated the isolated replay and matched all 152 observations byte for byte. The [16 earlier studies](benchmarks/open-model/compact/SYNTAX.md) have separate baselines.

The [manual workflows](benchmarks/open-model/compact/ACTIONS.md) separate model requests from execution. A fresh owner dispatch must select paid providers explicitly. Review answers and suggested copies by digest. Local checks covered a live Qwen request pair, the scoring path in a network-disabled Docker container and offline mock responses from GPT, Claude and Gemini. The hosted services and GitHub-hosted dispatch still need a live check. Keep provider keys in the protected environment only.

## Earlier project benchmark results

With the earlier syntax, the first local Qwen 1.5B trial found 7 of 9 files for reading but got no exact outputs, even with simpler instructions. It located 4 of 9 files for repair and returned no usable edits. Its weather program failed compilation. The [saved answers](benchmarks/open-model/project-tasks/evidence/) preserve failures and a separate accidental repeat. The [six-model trial](benchmarks/open-model/project-tasks/#six-model-results) records 126 attempts and a separate 18 with the right file supplied. No attempt passed end to end. The models selected the right file 13/54 times for reading and 15/54 for repair. One of 15 complete build submissions compiled and missed the wind rule. Three more replies were unfinished. Repeated tasks and shared CPU time limit interpretation. The offline audit uses frozen inputs to check the original requests and rebuild the report without executing model replies. Keep the projects and results out of training.

## Check the compiled cart on Linux

The [instruction inspection](verification/rattle/README.md#check-the-linux-instructions) runs on the Linux x86-64 release built with runtime inputs. It distinguishes the cart product from decimal input parsing and checks the overflow jump, panic location and unsigned print path. The PR job and the protected Rattle job request this check explicitly. Other targets retain their existing checks.

With the wider product checks from [#125](https://github.com/blastoinc/blasto/pull/125), the combined suite passed eight instruction tests and eleven mapping tests locally. Linux and WASI each matched two direct builds and passed 41 cart cases, two release boundaries and 16 runtime checks. The protected workflow also checks 19 arithmetic proofs and rejects ten deliberately wrong models. These checks add evidence about one executable. The [proof gaps](verification/rattle/COMPILER.md) still include mapping the machine instructions to the arithmetic model.

## Find a function across Blasto files

The [project map](docs/language/documentation.md#find-a-function-in-a-project) is an offline preview after 0.4.0. The shopping example finds `grocery` in `list.blasto`, its callers `item` and `main`, and tests on lines 13 and 14. Calls stay within the file. Only an explicit request for a single match returns its code or owner-maintained notes. The private cache stores declaration details. It never supplies paths to open. Each lookup reads local source bytes again and reuses unchanged entries. The map has no effect on model requests or `fix`.

For a file-only agent, `map --save` creates a portable [shopping example](examples/shopping/blasto-map.json). `map --check` compares the snapshot to a fresh parse. Five export tests cover stale bodies, unchanged lookups, isolation from user caches, incomplete scans, edited files and symbolic links. Both commands ignore the private cache. The local Linux run passed all 264 Rust tests, 12 syntax checks and 52 documented programs. The saved map guide fit both phone and desktop layouts. The cache sets Unix permissions only on Unix so the Windows build can also treat warnings as errors.

The eight lookup tests cover equal-size edits with preserved timestamps, deleted files, broken caches, duplicate names, isolation between files, symlinks, terminal escapes and notes. On Linux the [lookup benchmark](benchmarks/project-map.py) took median times of 6.09 ms with an empty map, 3.45 ms unchanged and 4.81 ms after a sibling edit. That run used 100 tiny files and nine samples per condition while another job was active. It includes command startup with warm OS caches. Repeat on larger applications before estimating savings. The site guide and offline agent index describe the same preview. Packages and the live site are unchanged.

The [offline question exercise](ai/README.md#ask-a-question-without-sharing-the-app) used a temporary three-file project. `node ai/check-focus.mjs` rejected stale or incomplete maps, duplicate matches and a changed signature. The class and shop prompts used 463 and 509 bytes with either lookup. On six new sets of saved replies, review asked two wanted questions, stayed quiet correctly twice, missed one reminder and chose the wrong order once. No model ran or owner decision changed.

## Remove one prefix or suffix

In the source preview after 0.4.0, `text.strip_prefix` and `text.strip_suffix` use Rust’s matching string methods. They remove one exact match at the requested end. An empty search or a missing match leaves the text unchanged.

All 16 [text cases](tests/text_edges.blasto) and all 24 [catalog examples](tests/functions.mjs) passed on native Linux and WASI. The cases cover accents, repeated matches, empty strings and matches at the wrong end. Run `cargo test --locked --test text_edges -- --include-ignored` with Node.js 22+ and the `wasm32-wasip1` target to check both builds. The syntax checks and 52 documented programs passed. The live site and packages are unchanged.

## Keep one way to write a text operation

The source preview accepts `let count: u32 = 3;` and infers a type when you leave it off. Existing programs and [core syntax v1](verification/syntax/) keep their meaning. The optional type checks a value without converting it. It works for integers, text and booleans. The list rules stay the same.

When an agent mixes familiar Python, Rust or TypeScript methods into a program, [check a copy](docs/language/cli.md#save-a-suggested-fix). The compiler can translate a short list of calls into Blasto text functions and suggest missing semicolons after ordinary local bindings. Declared helpers keep their meaning. Only a requested new file can receive a copy. A failed original check stays visible. The copy still needs a behavior check. The four-example guide now ships with the development compiler. Run `blasto doc --agent=examples` to print it.

All 226 Rust tests and all 12 syntax v1 checks passed locally. Calls to a declared helper leave the full eight-edit budget available. A failed save reports its path and keeps the original diagnostic. The [function test](tests/functions.mjs) checks the exact source of a five-edit copy before running it with two names on native Linux and WASI. One contains an accented letter. Both outputs matched. The test for a failing inline expectation confirms that saving a suggestion leaves the test unchanged.

## Repeat the small model test on different programs

The [second set](benchmarks/open-model/REPEAT.md) uses the same guides, reading adapter and compiler. The adapter took reading from 9 to 12 correct out of 32. All three writing guides solved 8 on the first try and 11–14 after compiler suggestions. The four examples cost fewer prompt tokens, but the public guide solved the most tasks after compiler help this time. Keep LoRA optional. Next test how to show spaces and punctuation clearly.

All 192 reference cases matched on native Linux and WASI. We reviewed 96 original programs and 15 changed copies. The compiler reproduced every edit and all six writing score files. We checked the requested helper calls and loops in 16 distinct passing replies. The [offline audit](benchmarks/open-model/test_fresh_v2.py) checks the 224 original replies, scores and review decisions without running generated code. It also checks for repeated sources in the training sets. This is one model and two small samples.

## Check a larger reading adapter and shorter writing guides

The [new experiment](benchmarks/open-model/FOCUS.md) uses one local Qwen model. Its reading LoRA trained for 144 steps on 576 input and output pairs from 192 programs. All 768 reference cases, including 32 new predictions and 160 writing inputs, matched on native Linux and WASI. The adapter gained six answers but lost three with identical instructions. The untuned model with the named reading guide answered 19 of 32 correctly, ahead of the adapter’s 15.

Four writing examples produced 22 complete answers, or 23 with one compiler pass. The public guide gave 16 and 19. The revised examples lost two decisions compared with the original four. We checked the 96 original answers and nine edited copies before running them, then repeated the checks with the reviewed compiler. Two otherwise passing copies skipped a requested helper. The [offline test](benchmarks/open-model/test_focus.py) checks the evidence without a model. It relies on saved execution outcomes and run labels. Repeat on independent tasks with loops before recommending new defaults.

## Check four writing examples and split the reading comparison

We [checked 32 new programs and 32 new writing requests](benchmarks/open-model/CARDS.md). The public guide led to seven exact predictions. The shorter reading guide alone led to six. Naming the inputs as well raised that to eleven. Qwen often got the wrong number even when it chose the right words. Run trusted code to check predictions.

The experimental writing guide from `blasto doc --agent=examples` gave 16 complete first answers and 20 after compiler suggestions. We checked all 128 original writing answers and 24 edited copies before execution. Linux and WASI agreed on all input pass or fail decisions. We also inspected [16 distinct passing helper answers](benchmarks/open-model/cards-review.json). Applying the frozen text adapter to the same prompts reduced the counts to ten predictions and twelve programs after suggestions. Keep the CLI defaults unchanged.

The new semicolon suggestion helped two out of three new replies where it fired. One copy still repeated the pier number. In the [earlier text study](benchmarks/open-model/COMPOSE.md), replaying the whole compiler pass on known examples brought the public, short, text and adapted setups to 5, 11, 12 and 10 out of 16. Those totals include the examples that motivated the suggestion. Keep them separate from the new scores.

## Grow the training set without repeating the same task

The [training archive](benchmarks/open-model/training-v2/) combines 400 programs from four separate pilots, 96 additional examples and 12 new writing problems. The export has 508 programs and 1,272 input cases. The new problems add 12 distinct patterns by a simple comparison that ignores names and literal values. Their 47 cases passed on native Linux and WASI. Future training still needs an independent evaluation split and a check on prompt lengths.

An [owner-only workflow](.github/workflows/training.yml) can ask one selected provider for up to eight helpers. A read-only job supplies fixed cases and checks them with the SDK in isolated containers. A separate writer can create new data files on a branch and open a draft. The workflow never trains a model, merges a change or publishes a release. Offline checks cover all three provider adapters, forged cases, failed isolation, duplicate programs, missing output, branch changes and the writer's scope. The live paid workflow still needs a first run on `main`. No language or website behavior changed.

## Keep new reading questions for evaluation

The [32 reading exercises](benchmarks/open-model/fresh-reading-v2/) cover words, decisions, loops and helpers equally. Native Linux and WASI matched every expected line. Use only the source and inputs for prediction. Keep the answers out of prompts and all exercises out of training. Next, compare the same model with the public guide, named inputs and a separately trained adapter.

## Check writing and reading with the same text adapter

We [tested 16 new text requests and 16 reading programs](benchmarks/open-model/COMPOSE.md). The text guide with LoRA solved seven writing tasks, up from five without it. One flower card lost a line break. Both setups got the same 11 reading answers right with the reading guide and named inputs. Keep LoRA optional. We checked all 96 reference inputs on Linux and WASI, reviewed the 64 writing answers before running them and replayed the full study from 112 saved replies.

The [development preview](docs/ERROR_HELP.md#missing-semicolon) can now suggest a semicolon between two consecutive `print` calls on separate lines in one block. It keeps comments, still requires a checked copy and leaves the original alone. Five of six known failures received a suggestion. Those five copies passed all five checks on both targets. Two pairs contained the same corrected code. Keep the first scores unchanged and test generalization separately.

## Show the opening line and check a helper’s answer

[Sixteen new writing requests](benchmarks/open-model/INPUTS.md) tested whether a typed opening line helps a model follow input order. Complete answers went from 1 to 2 for SmolLM2 and 6 to 8 for Qwen. SmolLM2 lost one working program. Both used more total tokens. Neither solved a text task. Keep the opening line optional. All 80 reference cases passed on both targets. We reviewed the 64 replies and checked eight passing answers for the required helper or loop. The offline replay needs no model.

Two Qwen programs used `return` in a helper. The [source preview](docs/ERROR_HELP.md#finish-a-helper) can suggest replacing a final `return total;` with `total` on a checked copy. The edit requires one space, a simple name, a semicolon and only whitespace before the closing brace. Skip namespaced helpers, routes, early exits and helpers that already mention `return` as a word. A helper named `return` anywhere also blocks the suggestion. Existing programs can still use that name.

One copy passed five cases and its own test. The other passed one case and failed its own test. These were known failures, so the original scores stay unchanged. The compiler tests cover the unchanged syntax and cases where it must withhold the suggestion.

## Check fresh writing tasks on both targets

Each of the [32 new requests](benchmarks/open-model/fresh-writing-v2/) has five different inputs. All 160 reference cases passed on both native Linux and WASI. The verifier checks which tasks require a loop or helper. Use the prompts for evaluation only. Next, score first answers and compiler suggestions separately, then inspect the passing programs for required calls and loop behavior.

## Check the guides with a second model

[SmolLM2 on the same 64 tasks](benchmarks/open-model/SMOL.md) improved from 3 to 9 predictions and from 0 to 4 complete first programs. With compiler help it went from 2 to 5. The shorter guides lost one prediction and one working program after corrections. Reuse the tasks for comparison across models only. Keep them out of training. No SmolLM2 adapter was used.

We reviewed all 64 generated programs and four changed copies before running them. Native and WASI agreed on which inputs passed. Both answers that needed a final source review used the right helper or loop. The offline checks reconstruct all 128 replies, reject a model mismatch and reject changes to scores on unedited copies. We kept the guides and syntax unchanged for the opening line comparison.

## Preview character counts, byte counts and repeated text

Source preview after 0.4.0. A model used `note.chars().count()` for a postcard and `stripe.repeat(3)` for a flyer. Blasto now [suggests the library calls](docs/language/cli.md#preview-a-compiler-suggestion) on a copy. It also recognizes `note.bytes().count()`. The two counts differ for accented text. A receiver must be a plain name. Repetition needs a decimal literal. No edits to tests, declared helpers, comments or string contents. The entire copy must still pass checking.

These were known mistakes in an exploratory run with a four-example guide. Keep all original scores. Both corrected programs passed five inputs apiece on Linux and WASI. Five separate checks per target covered empty text, accented letters, an emoji and spaces. A suggestion can still produce the wrong behavior. The developer chooses whether to use it.

## Test everyday programs with one guide per skill

We froze the compiler and guides for [32 reading and 32 writing tasks](benchmarks/open-model/MIXED.md). Reading went from 13 exact answers to 17 with named inputs and the reading guide. The short writing guide took complete first replies from 10 to 18 and used about 74% fewer input tokens. One compiler pass brought that to 19. LoRA got 19 reading questions and 15 writing requests right. Keep it optional. Both skills are below the goal of 26 per set.

All 192 reference inputs matched on Linux and WASI. We reviewed the 96 generated programs, then ran the originals and checked copies independently. The [15 distinct passing answers that required a helper or loop](benchmarks/open-model/mixed-review.json) used it correctly. CI reconstructs records and checks prompts, hashes, reviews and scores without executing answers or calling a model.

Afterward, we clarified the [public guide](docs/language/agent-card.md) and added a [hint for files missing main](docs/ERROR_HELP.md#missing-main). A parser error still fails the check. The hint is fixed text and never copies program values. Measure the revised guide separately.

## Keep spaces in labels

On [16 new requests](benchmarks/open-model/SPACING.md), putting spaces inside quoted labels improved the untuned model’s first answers from 3 to 8 complete programs. After one compiler pass the scores went from 4 to 13. The same comparison with text LoRA went from 4 to 8 first and 4 to 12 after compiler help. One LoRA answer ran out of tokens. Keep the adapter optional.

After seeing two failures, we added one opt-in suggestion for `name.replace('_', ' ')`. It suggests `text.replace(name, "_", " ")` on a copy. Both arguments must be single printable ASCII characters without escapes or quotes. Keep named helpers, comments and tests intact. The original file still fails to parse and the compiler must check the whole proposed copy. The preview solved two more known cases, reaching 15 of 16 on the untuned answers with spaces inside quotes. It still missed a word. Test on new problems before drawing a broader conclusion.

All 80 reference inputs passed on Linux and WASI. We reviewed all 64 first replies and the compiler edits before execution. The [offline checks](benchmarks/open-model/test_labels.py) reconstruct both compiler versions’ copies, check all prompt and reply hashes and compare the saved scores without contacting a model or executing a reply.

## Help a model follow exact instructions

Source preview after 0.4.0. An unknown `name.lower()` or `name.upper()` can now suggest a call to `text.lower(name)` or `text.upper(name)`. These change ASCII letters. They preserve the existing library, namespace and control flow rules. The compiler checks the entire proposed copy. Tests cover declared helpers, comments, extra arguments, wrong types, UTF-8 and unrelated errors.

On [40 new programs](benchmarks/open-model/LABELS.md), the plain model predicted 7 of 16 outputs with the public guide and 13 with the reading guide and named inputs. Writing went from 5 of 24 with the public guide to 7 with the text guide and 11 when quoting the output words. One compiler pass on those quoted answers reached 16. Only one extra completion came from the two new suggestion rules. After corrections, quoting lost `basket` and `dish` to missing spaces. The text LoRA lost one reading task and two writing tasks against the same focused prompts. Keep it off by default. The 80% target on at least 30 new tasks per skill remains open.

Checked the 16 reading programs and 120 writing inputs on native Linux and WASI, reviewed the generated programs, and checked the 16 named prompts against the CLI. The new offline CI check reconstructs the saved answers and compiler edits as data. It checks the scores and training separation without executing the model's code or calling a model. All 209 Rust tests, core syntax checks, 47 documented programs and the website demos passed locally.

## Put text and numbers on one line

Source preview after 0.4.0. The compiler accepts `print("Stop ", 7)` and emits a single Rust print with one fixed placeholder per value. User text cannot control the format. Pieces are evaluated before output. The CLI tests cover 1 to 64 pieces, a missing argument, a bad type, repeated text, braces and overflow. Core syntax v1 stays unchanged.

On [24 new tasks](benchmarks/open-model/PRINT.md), the original text guide yielded 1 complete program with the prior compiler and 4 with the new one. Teaching the new form brought that to 12. The latest `doc --agent=text` includes the example. Use the matching local guide for earlier compilers. On the 32 earlier tasks, the new guide gained complete programs but regressed on `parcel`, `pantry` and `receipt`. After suggestions it passed 76 individual inputs instead of 78. Keep testing exact spacing, punctuation and the requested words.

## Label inputs and check suggested text operations

The [paired study](benchmarks/open-model/PAIRED.md) compares 32 new reading programs and 32 new writing requests. With the same untuned model, correct predictions went from 4 to 7 with a shorter guide and to 15 with a new question format. The local command `doc --read-prompt` reproduced all 32 pairs of messages. It requires an explicit file and JSON output, checks the arguments and rejects standard input. Its output includes the entire source, so review it before sharing.

On the writing requests, 2 complete solutions became 6 with the text guide. One pass of compiler suggestions took that to 9. The compiler now offers checked calls for text searches, replacements and joins on a copy. An incorrect test for a prefix still compiled. Keep behavioral tests and human review. All 160 inputs for the writing references and 32 reading outputs matched on Linux and WASI.

## Keep text training optional

On [16 new requests](benchmarks/open-model/EXPERIMENTS.md#text-adapter) the text LoRA raised complete answers from 3 to 6. On the earlier 16, the count rose from 5 to 7, with one regression. Two answers repeated code until they ran out of space. Reading fell from 8 to 4 exact answers on the same 32 programs. Use the plain model and reading guide to predict output.

We checked all 344 distinct training and reference programs on Linux and WASI. The text trial uses 64 training programs with 170 inputs. Training and evaluation share patterns. Keep model calls out of CI, the website and the compiler. No weights ship with Blasto.

## Choose a guide for the job

The source preview has separate offline guides for [working with text and predicting output](docs/language/cli.md#pick-a-guide-for-a-specific-task). The general `doc --agent` command keeps its existing behavior. The compiler includes all three guides. The website checks their examples on native and WASI.

On [16 new text tasks](benchmarks/open-model/text-writing.json) the untuned 1.5B model solved one with the general guide and five with the text guide. The text guide used 28% fewer prompt tokens. Eleven programs still failed. The reading guide makes the earlier named-input prompt available offline. No new reading score is implied.

## Include the last number

Write `1..=3` to visit all three seats. In the source preview this works for loops and generated tests. Existing `1..3` still gives 1 and 2. Both bounds are read once. Wider counting keeps the final value safe even at the largest integer. Loops reserve the full budget before starting and test ranges still share 256 cases. Core syntax v1 stays unchanged.

We replayed the original [small-model answers](benchmarks/open-model/EXPERIMENTS.md#inclusive-range-replay) after seeing this mistake in several programs. The short guide’s saved answers went from 8 to 11 complete solutions out of 32 without edits. This measures a compiler improvement on known programs. Use new tasks to evaluate the updated guide.

## Small models come first

Try `blasto doc --agent` in the latest source. It prints a short writing guide offline. On 16 new tasks the first version improved fully checked answers from two to five and used 71% fewer prompt tokens. Six answers got all outputs right. One failed its own test. Neither model retry rescued any of the eight rejected programs.

On 32 blind reading tasks, Qwen predicted four outputs with the previous guide. Naming the inputs and giving two examples raised this to eight. A separate reading adapter scored seven. [The LoRA trials](benchmarks/open-model/EXPERIMENTS.md) stay experimental. Use the untuned model with named arguments for reading and the short guide for writing. Run trusted code before relying on any answer.

The new `check --json --suggest` offers edits on request. It leaves your file and tests alone. We use the parser to tell calls apart from strings, comments and declared helpers. We reject a proposal unless a separate, ordinary check accepts the entire copy. This catches bad types but cannot guarantee the right answer. Run the tests on trusted code.

On the same 16 writing tasks we used to design these rules, four more programs passed all input cases. One skipped a required loop. We count three additional complete solutions. On 32 independent tasks with the short guide, a ferry calculator started compiling but still failed when a trip was partly full. The short guide stayed at eight complete solutions. The previous guide gained one to reach nine. Appending 22 library examples to the short guide gave nine, but still missed all eight text problems. See the [separate measurements](benchmarks/open-model/EXPERIMENTS.md#compiler-suggestions).

In the first round we verified 248 distinct training, reading and reference programs on native Linux and WASI. Use new independent programs for the next comparison. Keep the [Rattle objective](verification/rattle/COMPILER.md) and target-specific proof gaps separate from the model scores.

## Read a file of expenses

[The expense example](examples/expenses.blasto) checks each amount before printing a total. A typed `main` parameter still accepts `+2`. Explicit text conversions use a smaller rule with decimal digits and an optional minus on signed types. A 64-bit total holds even 1,024 maximum 32-bit amounts. Files with more than 1,024 parts, counting blank lines and the final newline’s empty part, need a future streaming reader.

We kept the [AI edit checks](tests/repair.mjs) numeric when compiling a suggested expression, including during generation and single-body review. The compiler gives local hints for compound assignments, immutable values and a common text call. It never asks a model automatically.

## Priorities and language compatibility

The immediate target is a useful language for everyday programs. Spend about 70% of development effort on syntax, functions and Rust-backed libraries. Keep the [fully verified compiler in Rattle](verification/rattle/COMPILER.md) as a long-term goal. The existing Rust compiler is still the development path.

- [Core syntax v1](verification/syntax/) protects specific working forms. All six programs produced the expected output on native and WASI. All six invalid programs failed on the expected line. The [grammar](docs/language/syntax.md#compact-grammar) includes additional preview syntax.
- [Count three guests](examples/guests.blasto). Split a line at each comma, ignore blank names and pass the list to a helper. Lists are borrowed at the call. Iterating can still copy individual items. List results, nesting and direct list inputs to browsers or routes remain unsupported. Name both lists before choosing between them with `if`.
- [Tested all 22 library examples](tests/functions.mjs) with native and WASI builds. Browser WebAssembly also ran a helper that splits text, passes a list to another helper and updates the original afterward. Both targets rejected bad bounds and oversized results. PHP matched 37 library cases on both targets including the new string operations. The importer rejected 36 unsupported cases.
- [Qwen 1.5B](benchmarks/open-model/) passed 0 of 8 fresh tasks with the original `llms.txt`. With a runnable example and short syntax notes it passed 4 of 8 on output, or 3 of 8 requiring the requested argument type. Rust passed 4 of 8. Blasto still missed all four harder tasks. Prioritize checked input conversion and actionable errors, then measure one correction before training. A separate local repair initially returned extra fields. We added one worked example to the local prompt and kept the strict reply checks. Qwen then suggested verified fixes for both [cart](examples/cart.blasto) and [seats](examples/repair/seats.blasto). Neither was applied. Try more unseen tasks before drawing conclusions.

## A short demo and Windows installation

The [earlier video](https://github.com/blastoinc/blasto/blob/ad53138f5ffd7c9cd23da57736f7ec270f4b1cb4/website/public/blasto.mp4) illustrates the owner's decision to request a fix and review a one-line draft. It plays on demand with a text description and no external player. The homepage uses the video in place of a separate graphic and keeps the written steps behind one link. Check the poster, playback and WinGet copy button at desktop and phone widths. The first WinGet submission was closed without a merge on December 22. Keep the signed MSI as the Windows download until the package appears in the catalog.

## Try these first

Build once from a checkout with Rust 1.88+, Cargo and a native linker.

```sh
cargo build --release --locked
target/release/blasto run examples/gate.blasto -- Alex 4 3
```

Three guests fit into four seats. The answer is `Alex`. Change `3` to `5` to see `Waitlist`. You can also change the inputs [in the browser](https://blasto.dev/#examples).

To see an AI correction without installing a model, use Node.js 22+ and the WebAssembly target.

```sh
rustup target add wasm32-wasip1
target/release/blasto fix examples/cart.blasto --reply examples/repair/cart-reply.json
```

Three $5 items cost $15. A test catches the $8 mistake. An AI assistant suggested multiplying the price and quantity. Blasto checks its saved answer on both targets. The original stays unchanged.

## Where Blasto runs and how it checks a fix

The [goals](GOALS.md#one-codebase-optimized-for-each-target) separate working command-line, Docker and web examples from the longer-term goal of supporting all kinds of software. The [first embedded test](PLAN.md#processor-coverage) needs a real board. There is no tested firmware build yet.

Table templates remain available in the [language guide](docs/language/syntax.md#put-a-price-in-a-table). The [parser](src/template_tag.rs) accepts fixed table tags and restricts `scope` to header cells. [CLI checks](tests/cli.rs) cover escaped closing tags, invalid attributes and unbalanced rows. All 179 local tests passed. All 40 guide programs matched on native and WASI. The template checker does not validate the full HTML table structure.

## From a cart helper to nineteen checked claims

The [GitHub Action](.github/workflows/rattle.yml) builds AnTT from a pinned [Rattle revision](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt) after relevant changes to protected `main` or an owner dispatch. It can read public code and has no signing, publishing or model access. The [Linux PR check](verification/rattle/check.py) runs without the proof tools.

The script reads one pure two-argument multiplication at the location Blasto reports and checks the whole emitted Rust file. It builds two math models and compares the generated [proof file](verification/rattle/Cart.antt) with the reviewed copy. Eleven [mapping tests](verification/rattle/test_mapping.py) cover operand names, types, new statements, wrong operators, missing claims, changes around the helper, mismatched release bytes, silent overflow and distinct changes that must fail the proofs.

Locally, AnTT and its second checker accepted nineteen proofs with no axioms or native answers. The calculations agree over whole numbers. Zero items cost zero, one costs its price and both totals fit whenever the price fits. Changing just the Rust operator to addition broke agreement. Changing both broke both rules. The new model checks any price, quantity and limit. It returns the exact product when it fits and no value on overflow. A version that returned zero on overflow failed the proof. Linux and WASI each printed the expected zero, passed 41 calls and handled the last safe and first overflowing prices for two items in release mode.

Four proofs cover the high and low parts of the product for any positive base. Together the parts recover the product. Both fit if the inputs do. The model returns the low part exactly when the high part is zero and agrees with checking the full product against the limit. Using the wrong high part, the wrong low part or a reversed decision failed the expected claims in three fresh caches. The model has no instruction decoder or runtime.

Six more claims cover the highest safe price. Divide the maximum unsigned value by the quantity, using one for an empty cart. The price fits, all prices up to it work and every higher price within the input range overflows. For 32-bit inputs, this agrees with checking the full product and its high and low parts. A wrong limit, one extra dollar and removing the empty cart safeguard each failed the expected proofs. A separate Python test compares the boundary formula with direct multiplication for every input pair at widths one through eight and checks five 32-bit examples. Python and the executable remain outside the proof.

Two more proofs cover the size of the intermediate result. For any input width, twice that width holds every unsigned product. For two 32-bit inputs, checking the high and low parts of the 64-bit calculation agrees with the price rule. The proof failed as expected when we kept only the low half. Both targets rejected the largest price multiplied by the largest quantity. Dropping the high half here would give a total of 1.

The release demo can become a constant at compile time. A second entry point reads the price and quantity at runtime. We checked that its generated Rust changed only as expected. Both release files on each target matched direct builds of the inspected Rust with the same toolchain and flags. Each target passed seven products, six overflows and three invalid calls. Matching builds on one machine can share a toolchain bug.

We still trust the extraction and the mapping to whole numbers. Proving runtime overflow behavior for all inputs and verifying the [compiler on each target](verification/rattle/COMPILER.md) remain open.

## A rule that stays in place during a repair

In the source preview after 0.4.0, run `target/release/blasto test examples/empty-cart.blasto`. Two $2 mugs cost $4. Adding the numbers also gives $4. The [empty-cart rule](docs/language/syntax.md#test-a-rule-across-several-prices) catches that mistake. It checks every whole-dollar price from $0 through $15.

- [The compiler](src/frontend/test_ranges.rs) turns each value into a concrete test before building the program. This keeps the same test and repair paths. It adds no loop to the app. Each failure shows its inputs and the line where the rule starts. The expected value can use the range number, never a calculation being repaired.
- The source preview accepts quoted text in a range test. Reports keep the original spelling and escapes. The [range tests](tests/range_text.rs) cover text inputs and answers, coverage counts and both size limits. With the WASI target and Node.js 22 or later, run `cargo test --test range_text -- --include-ignored` to check both targets.
- [Native and WASI](tests/repair.mjs) agreed on the 17 calls and all 15 failures in a broken copy. A shortcut failed only at $15. A correct saved answer passed all 17 checks. [The draft test](tests/draft.py) also rejected a suggestion that passed three ordinary tests and two extra tests. The correct simulated draft preserved the rule. No model or real GitHub draft was needed for this test.
- Reject empty ranges, out-of-range argument types and more than 256 generated cases in the combined source. [Private rules](tests/hidden.mjs) use the same limit and stay out of model requests. Do not put secrets in inline tests.
- [Rattle](https://github.com/anthropics/rattle#overview) inspired the comparison with formal contracts. Blasto supplies evidence for the selected inputs. It makes no proof or speed comparison. [Save the example](docs/EXPLORE.md#keep-the-example-as-a-test) after choosing the right answer.

## Keep a bug from coming back

In the [seating example](docs/EXPLORE.md#compare-two-answers), both versions count children correctly. One forgets an adult who comes alone. The developer decides that one adult needs one seat. The source preview can [save exactly that test](tests/explore.mjs) without editing either program.

- `explore --expect` repeats the search and checks the call, the first finding and the answer’s type. The answer may differ from both programs. `--save-as` creates a new file only after the existing checks pass. The finding still exits with status 1. Agents can look for `example.saved`.
- `test --extra-tests` shows the filename, line and answer on failure. Both targets caught the missing seat, including in a file with no existing tests. The extra file also worked with coverage. `fix --hidden-tests` keeps the test out of AI requests. Neither command treats a private case as permission to start a repair.
- Keep this as one example. A rule about every possible number of guests needs a separate decision. [Try a rule](docs/EXPLORE.md#try-a-few-more-guests) in a separate file for zero through three adults. It shares the same limit of 256 generated cases. Measure larger samples before raising it.

## One template syntax for Blasto pages

The [ticket desk](examples/browser/page.blasto) builds both sets of headings with one template. The `cgi` flag selects the price path at build time. Both builds ship the same JavaScript and keep Blasto source out of the public directory. The [hosting check](examples/browser/test-hosting.py) compares native and WebAssembly pages, including the escaped text and the exact price path.

The homepage uses templates for visible labels, versions and copy commands. Its rendered HTML matches the previous page byte for byte. The Cloudflare guide shows a short template beside the greeting. Keep fixed links, controls, scripts and style rules outside variable text. HTTP handlers continue to return JSON.

## Shared hosting and standalone servers after 0.4.0

The [ticket desk](examples/browser/) uses one price function for a Worker, a standalone program or CGI. Use `.blasto` for source and `.cgi` for the generated executable. The browser files and CGI folder are built separately. Only the executable belongs in the host's CGI folder.

- [CGI](examples/browser/cgi/) handles one GET request per process. The server and CGI use the same query rules, status codes and JSON. The CLI tests cover invalid fields and paths, Unicode, panics, body rejection, missing routes and failed builds. CI also checks the six-file upload folder and calls its executable.
- [Local hosting tests](examples/browser/test-hosting.py) exercised Apache 2.4 with CGI and the standalone server behind Apache and Nginx. Each returned $20 for five tickets. Chromium verified all three at phone and desktop widths, including offline seating and an explicit price request. The tests reject extra prices, repeated fields and invalid methods. The Apache CGI test runs with the standalone server stopped.
- No real cPanel account was used. Confirm native CGI, `PATH_INFO`, permissions and binary compatibility with the host. Check customer traffic and process start costs before considering FastCGI. An Apache-specific module would need separate maintenance and share the web server's process.

## Call a Blasto function from JavaScript after 0.4.0

- In the [ticket desk](examples/browser/), `shop.seating(5)` returns **Two rows**. The compiler generates `blasto.mjs` and `program.wasm` from one selected `!pure` helper. It checks the original `main` but the page never calls it. Files with server routes are rejected.
- JavaScript checks inputs and matches the function name and types against a WebAssembly custom section. This catches a mismatched interface. Use trusted builds only. Each synchronous call starts a fresh WASI instance and reads one result. Heavy work can block the page. Measure repeated calls before adding direct WebAssembly exports or background execution.
- [Node checks](tests/browser.mjs) cover native agreement, types, limits, wrong files, overflow and recovery. In Chromium at desktop and phone widths the page downloaded one seating module. Changing the count worked offline. The price button alone requested a quote and five tickets cost $20. The server source and compiled Worker stayed outside the public folder. The three existing blasto.dev demos retain their own isolated runner.

## Live Cloudflare example

The Cloudflare guide uses the same navigation and GitHub button as the homepage, documentation and contact page. The site check compares the four headers. Shared styles keep the same links visible at each screen width.

[The guide](https://blasto.dev/cloudflare/) demonstrates all three paths. Blasto builds the page. Clicking **Run on Cloudflare** requests a greeting from a single server function. The cart stays in a separate browser worker. The server adapter passes only the UTC hour to the compiled function. It returns the text with a timestamp and an optional Cloudflare data center code. Public inputs cannot set the hour or supply code. The response requests no caching.

Offline checks cover all 24 hours, invalid input, missing data center codes and the fallback to static assets. Live checks compare the server time and greeting, the pages, scripts, security headers and missing page. The site now uses Workers requests for this endpoint. Monitor usage before adding more server examples. No new credential or package release is needed.

## HTML templates after 0.4.0

Try `target/release/blasto examples/shops.blasto`. Two shops appear in a list. The compiler checks a [small set of tags](src/template_tag.rs), names and block structure at build time. [Templates](src/template.rs) use the existing HTML escaping rules. A name can only fill a text slot. A template produces an ordinary string, so the caller must still place it in an HTML text context. Keep attributes fixed. Dynamic URLs, scripts, styles, external files and raw substitutions are outside this version.

- The [homepage](https://blasto.dev/blasto/) uses templates for package titles, step labels, provider summaries and command labels. Compare the complete page before and after changes on native and WASI. A template should need no interpreter or browser library.
- Check the [tests](tests/cli.rs) for wrong names and types, literal values that resemble template instructions, both branches, scope and output limits. Template loops use the range loop allowance and trigger the same restrictions on AI repairs. Keep browser demos prebuilt.

## PHP imports and the homepage after 0.4.0

[The PHP adapter](src/import_php.rs) uses the maintained Tree-sitter PHP grammar. The [shared import driver](src/import.rs) handles the input limit, syntax errors, function selection, dependencies, cycles and final compiler check. `--list` gives an estimate. Only a successful conversion produces checked source. We do not execute PHP during either operation.

- [PHP comparison tests](tests/import-php.py) use a pinned 64-bit PHP 8.4 image without network access. They compare results with generated native and WASI programs. These cover tickets, branches, local values, helper calls and JSON escaping including emoji, slashes and control characters. They also check that unknown calls, flags, mixed arrays, coercions and unsupported dependencies cannot produce a partial file.
- The checked-in [library names](src/builtins.rs) map to [small Rust implementations](src/builtins.rs.template). No arbitrary crate may be selected by name. Ordinary programs can still borrow text. A program using the new text functions uses owned strings. This makes returning generated text safe, but copying large strings can cost time and memory. Join, JSON and HTML output have a 1 MiB limit per operation. This does not prevent all memory exhaustion. Measure it before recommending these functions for large inputs.
- [The homepage](https://blasto.dev/blasto/) renders to static HTML at build time. The [Cloudflare guide](docs/CLOUDFLARE.md) traces that page, a browser demo and a separate API request. CI compares it byte for byte with a WASI render. The demo worker, scripts and styles stay separate. Keep the contact and documentation pages static for now. New HTML requires reviewed markup, escaped text and fixed link destinations.
- The first compiler build needs a C compiler and downloads locked dependencies. Future Cargo releases verify the package without credentials, compare the rebuilt archive checksum and avoid executing dependency build scripts in the upload step. The [notices check](packaging/notices.py) covers the compiler lockfile. Use `blasto --licenses` to read the notices. SDK, Homebrew, Docker and CI fetch dependencies before their offline compilation step. The shipped 0.4.0 formula stays pinned.
- Check the release binary’s help for `--list`. The installed 0.4.0 CLI still accepts only one integer function. There is no package release for this development work.

## Language work after 0.4.0

Run [the lunch example](examples/order.blasto) from a current checkout. The prices add up to 9. The example in the comment runs only when explicitly selected with `test --doc`. Static analysis also finds the ordinary test and the call from `main`. The development binary still reports 0.4.0. Check for `explore` in the help before using these features.

- The [menu example](examples/affordable.blasto) counts two prices of $5 or less. The development compiler accepts `for price in prices`, `if` statement blocks, `else if`, optional `else`, `while`, `break;` and `continue;`. When `if` produces a value, it still needs a value on both sides. The [syntax guide](docs/language/syntax.md#check-each-price) shows both forms.
- For a missing `in` or opening brace, the parser shows a complete `for` loop for `main`. The [loop checks](tests/loop_guidance.rs) verify the JSON line and column, check both suggested loops and confirm the file stays unchanged.
- The CLI and WebAssembly tests check scoped names, skipped items, nested loops, coverage and the exact limit. A `while` loop spends one iteration each time the body runs. Lists and ranges reserve their full length, even when you exit early. Keep that rule predictable for existing programs.
- Lists have fixed lengths and can hold scalar values or flat records. All loops share a per-execution budget of a million iterations. This limits loop work, without limiting every kind of computation. Repair, generation and `diff --only-body` decline programs with loops or mutable bindings.
- The [comparison](docs/CHANGE_REVIEW.md) covers one file. It reports edits to ordinary tests and attached examples separately, without running them. Check permissions outside the file separately. [Exploration](docs/EXPLORE.md) tries up to 256 pairs and compares native and WASI answers. It gives evidence within the search range. Only use trusted programs.
- [Recovery hints](docs/ERROR_HELP.md) use a small set of recognized errors. Some depend on the underlying Rust compiler's wording. The [Worker check](docs/language/worker.md#check-before-building) cannot verify a remote deployment, account limits or traffic.
- Local checks included Rust tests, CLI fixtures, generated OpenAPI versus HTTP responses, a Worker, native and WASI runs and the [simulated incident workflow](examples/alerts/README.md#follow-a-crash-to-a-draft). The original endpoint remained unchanged after the sample draft. No live model or provider account was needed.

## Give a useful reply when an item is missing

Run `target/release/blasto examples/menu.blasto` from the source preview after 0.4.0. There are two items. Asking for the second prints `Soup`. Asking for the third prints `No item here.`

- Use `if let item = items[position]` for one lookup or `if let count = u8(value)` for one conversion. Each evaluates its input once. The result exists only on success. Keep a final `else` for the other case. Ordinary indexing and conversions still stop on failure.
- The compiler uses the same checked operations for both forms. A missing item cannot silently become the first item. An oversized number cannot wrap to a smaller one. Grouping a large decimal literal in parentheses now preserves its range.
- [Six requests](tests/menu-cases.mjs) check the standalone server, CGI and the prebuilt Worker module locally. A missing item gets the app's reply. A negative or oversized position gets HTTP 400 before the app runs. The next valid request works. [List tests](tests/growable.mjs) compare native, WASI and browser behavior. [CLI tests](tests/cli.rs) cover scope, types and release builds.
- Each check covers one operation. A failing argument still stops before that check. Use the separate statement below to check an edit.

## Keep the list after a failed edit

In the source preview after 0.4.0, run `target/release/blasto examples/remove-item.blasto`. Trying to remove the second item leaves the milk in the cart. Change the position to zero to remove it.

- `if try` handles one `push`, `set` or `remove`. A final `else` is required. Edits stay visible as statements. Calls and variables named `try` still work. A plain update still stops on a bad position or a full list.
- An update with too few or too many arguments shows the expected call using your list name. The [list checks](tests/list_guidance.rs) verify error positions for plain updates and `if try`. They also cover mistakes inside an argument and helpers with the same names.
- Every form checks the position and applicable limits before changing the list. [Tests](tests/growable.mjs) compare native, WASI and browser results at 1,024 items and 1 MiB of text. A replacement one byte too long fails. Removing another item then frees room to add one. [Compiler checks](tests/cli.rs) reject writes through a view or during iteration.
- The [Linux SDK check](packaging/sdk/test.py) runs the example and builds the pantry with an empty tool search path. The [save test](tests/cli.rs) fills a cart with 1,024 records. A rejected addition prints a friendly error, leaves the input alone and creates no new file.
- This handles the update itself. A bad argument can still stop before the edit. Earlier edits stay in place. The failure branch gets no error details. Files with updates remain outside automatic expression repair.

## Tell an empty list from a damaged one

Run `target/release/blasto examples/first-item.blasto` in the source preview after 0.4.0. A full list gives `Milk`. An empty one gives `Your list is empty.` A missing bracket gives `Check your list.`

- `if (const items: string[] = JSON.parse(saved))` reads the complete list once. Use its name only on success. A required `else` handles damaged input, a type mismatch or a list over the decoder limits. An ordinary declaration keeps its strict behavior. Both forms share the same reader.
- [Stop a bad save](examples/check-list.blasto) with `fail` in `main`. A fixed message avoids echoing the input. `--save-as` keeps the output private until the process succeeds. These new forms stay outside automatic expression repair.
- [Native, WASI and browser checks](tests/decode.mjs) distinguish a valid empty list from malformed data, reject a 1,025th item and read good data on the next call. [CLI tests](tests/cli.rs) check scope, type errors and a failed save after partial output.
- A check on the decoder covers decoding only. The example uses a second check for the first item. The program cannot recover from a failed expression that prepared the text or an input rejected before `main` runs.

## Find the bad item in a saved list

In the source preview after 0.4.0, [give the pantry a number instead of a name](docs/language/cli.md#find-the-bad-item). Native and WASI commands point to the second item. They stop before printing a new list.

- Strict and guarded reads use the same decoder. It tracks the item number and the declared field while reading each value. Only a strict failure formats a message. Field names come from the source declaration. A bad key in the input gets the fixed message `unknown field`.
- [Saved list checks](tests/decode.mjs) cover repeated, missing and unknown fields, wrong types, bad separators, integer bounds and item 1,025. Synthetic private text must stay out of errors. [File checks](tests/streams.mjs) include the documented pantry mistake and a broken escape.
- Browser calls can still throw a generic exception. The [example with a fallback](examples/first-item.blasto) takes the same quiet branch on all three targets.

## Ask for a smaller list

In the source preview after 0.4.0, the [save example](examples/check-list.blasto) asks you to check a bad name or shorten a list that exceeds the limit. Both failures cancel the save.

- [Check the list size](docs/language/syntax.md#check-the-list-size) with `else (const tooBig)`. A guarded `JSON.parse` can give its failure block one read-only boolean. A plain `else` still handles either problem. An existing `else if (full)` still checks your variable.
- The [reader](src/decode.rs.template) separates size limits from invalid data before formatting any message. It checks the input bytes, decodes each item and then tries to add it. A bad item at position 1,025 fails the type check first. A valid extra item hits the size limit. Neither branch gets a partial list.
- [Compiler checks](src/frontend/guards.rs) and [CLI tests](tests/cli.rs) cover single evaluation, scope, name collisions, source lines and mixed conditions. [Decoder tests](tests/decode.mjs) compare native, WASI and browser results. A direct [reader test](src/frontend/growable.rs) checks the 1 MiB boundary because the browser and standard input can reject larger values before the decoder runs.
- Website checks exercise both messages and confirm the output name is still available for a good save. Browser storage still belongs to the host.

## Use a real file with the pantry program

Build the [pantry example](docs/language/cli.md#read-a-grocery-list-from-a-file) from the latest source after 0.4.0. Run `./pantry Bread < yesterday.json` with `["Milk"]` in the file. The result is `["Milk","Bread"]`.

- `@stdin` marks one string parameter on `main`. The shell opens the file. No helper can open a path. Check argument errors before reading. Reject a terminal, invalid UTF-8 and streams over 1 MiB. Keep tests, web handlers and automatic expression repair separate from this input.
- [Native and WASI tests](tests/streams.mjs) use real input and output files, reopen the list, add the same name twice and compare exact bytes. The CLI tests check documentation, parameter placement and errors.
- Use `blasto run --save-as` to save a new copy. Stage the output after a successful run, sync it and link it under a fresh name. Refuse existing files, links and results over 1 MiB. The destination folder must support hard links. An abrupt interruption may leave a private temporary directory. This protects the old copy. It gives no power-loss guarantee for the new name. On Linux, two writers tried the same name. Exactly one succeeded. Interrupting a run that was waiting for input left the destination absent. Replacing an existing file and coordinating shared edits remain future work.

## Reopen yesterday’s groceries

Run `target/release/blasto examples/reload.blasto` from the source preview after 0.4.0. The program reads `["Milk"]`, adds bread and prints `["Milk","Bread"]`.

- Keep the item type in the declaration. `json.decode` reads one list directly and checks every value against that type. It accepts flat records in any field order. It rejects missing, repeated and extra fields. This keeps an app from silently dropping information when it saves a list again.
- Programs that only encode JSON leave out the reader. The decoder uses safe Rust and needs no extra library. It limits the input to 1 MiB and the result to 1,024 items. The browser bridge still limits string inputs to 4,096 bytes.
- [Compare reloads](tests/decode.mjs) on native, WASI and browser builds. Check duplicate names, non-English text, damaged input, wrong types and a fresh call after failure. CLI tests also check the largest integer values.
- The program takes text from its caller. A strict read ends the call on bad data. Use `if let` when the caller can handle an error.

## Two cartons of milk

Run `target/release/blasto examples/groceries.blasto` in the source checkout after 0.4.0. Checking off the second carton and removing the first leaves a checked carton. The program prints `true`.

- Start empty with `let mut cart: [Item] = [];`. The brackets say which kind of item the list accepts. Only the original list can use `push`, `set` and `remove`. A second name borrows a read-only view until its last use. Reading an item by position gives you a value you can keep.
- Each list allows 1,024 items and 1 MiB of UTF-8 text across all fields. Replacing or removing an item releases its share. These limits count contents, excluding spare storage and allocation overhead. They do not cap the whole program.
- [Cross-platform checks](tests/growable.mjs) cover identical names, escaping, invalid positions, both limits and recovery on the next browser call. Local changes stay outside automatic expression repair. The [browser app](examples/shopping/) still uses JavaScript for its live list and storage.
- The [pantry command](examples/pantry.blasto) now separates reading a saved list from updating it. Use `--save-as` for a separate copy.

## A name and a price in one record

Run `target/release/blasto examples/products.blasto` from the latest checkout after 0.4.0. Tea and soup cost $9. Use `doc examples/products.blasto --json` to read the field names and types without seeing the values inside the function.

- A record has 1 to 16 scalar fields. A file can declare 32 types. The compiler checks all fields, including when the type appears below the code that uses it. Reading a field leaves the record available for another use. A record can live in a fixed or growable list.
- Blasto checks the whole set of field names before suggesting a spelling. It lists missing fields in declaration order with example values. The [record checks](tests/record_guidance.rs) compare terminal and JSON messages, cover ambiguous spellings and repeated fields, and check that values and comments stay out of those errors.
- `json.encode` writes fields in declaration order. Tests cover strings, booleans, numbers, escaping and the shared 1 MiB output cap. The compiler uses owned text in files with records. Passing a named record to a helper borrows it for that call. Reading a text field, returning a record and copying items out of a list may still copy data.
- Ordinary `diff` shows which record definitions changed. Expression-only edits, including live trials, reject files declaring records. Keep extra tests limited to tests. Future work includes saving changes to a chosen file.

In the [tea example](examples/tea.blasto), `tea()` gives the entire product to `price`. Both helpers are marked `!pure`. Passing a record leaves the caller’s copy intact. Tests check that two different record types cannot be swapped even if all fields match. The compiler keeps the existing inputs and results for `main`, web routes and JavaScript. Test suggestions still need individual values.

The [record benchmark](benchmarks/records.py) checks whether a product is affordable at 100,000 different budgets. On one shared Linux x64 machine with Rust 1.88, the median for a four-byte name went from 2.134 ms to 0.885 ms. For a 4,096-byte name it went from 7.414 ms to 0.885 ms. Each build ran 101 samples per name length, including startup. The earlier compiler was `be33ae6`. These are local observations on one short program. The compiler can simplify the loop. Tests check the generated borrow and the result without imposing a timing threshold.

The [shopping list](examples/shopping/) uses a Blasto template at build time, then creates each item as a Blasto record in WebAssembly. JavaScript updates the page and stores the list locally. A single build joins the page sections with the trusted assets. The offline file and server index are identical. In Chromium, adding, checking, removing and undoing worked offline. Reopening the page in the same browser profile kept the changes. A separate check covered unavailable storage and a damaged saved list. Browser storage can be cleared. No server receives the list.

## Namespaces in one file

In the source checkout after 0.4.0, run `target/release/blasto examples/totals.blasto`. The cart prints 10 and the invoice prints 12. Run `target/release/blasto doc examples/totals.blasto --affected cart.total` to see who uses that total. No imports or package downloads occur when resolving these names.

- Use one dot and spell the name in full. The compiler keeps `a_b.c`, `a.b_c` and `a_b_c` distinct and reserves library prefixes. The tests check forward calls, typos, duplicate definitions, comments, coverage on both targets and plain web entry points.
- Keep browser exports and route names simple. They can call grouped helpers. Model commands, saved repairs, strict change checks and live fixes still require a plain target. Tests check that a qualified target cannot trigger a model request or overwrite the source.
- Next, design visibility and imports across files. Keep one-file programs useful without any project setup.

## Decisions to review

| Decision | Why | What we checked |
| --- | --- | --- |
| Ask for a repair only when a test fails. | A passing program needs no repair call. | [Fix](docs/language/fix.md) makes one request with the signature, calculation and first failure. [Generation](docs/language/generation.md) fills one missing calculation. Both local server formats passed with synthetic replies. Real model quality remains unmeasured. |
| Make saving a separate choice. | Keep an assistant from silently rewriting a file. | [Tests](tests/fix.mjs) cover preview, failing suggestions, a concurrent edit, an existing backup and a successful `--apply`. Verified fixes get an independent backup, even if an editor can still write to the old file. No deployment is triggered. |
| Generate safe Rust and build HTTP support into the server. | A standalone server can run without a separate language runtime. | [Local HTTP](docs/language/web.md) passed the greeting, 606 prices, invalid queries, concurrent requests and overflow recovery. The [Worker prototype](docs/language/worker.md) passed locally in Node and Wrangler. It has no public endpoint. |
| Import a small PHP function first. | Preserve behavior before tackling a whole application. | [PHP, imported and handwritten code](examples/migration/) agreed on 606 prices across five runs covering PHP and both Blasto targets. The importer rejects unsupported syntax. It cannot convert a PHP application. |
| Offer the small CLI and an optional [Linux x64 SDK](packaging/sdk/). | Agents can start in a clean workspace. | The initial offline kit was about 166 MiB and ran without development tools on PATH. The expanded checks cover guest inputs and PHP import. The SDK requires compatible Linux system libraries. Model and replay commands still use Node.js. |
| Keep examples easy for a new programmer to follow. | Start with a familiar task, show the result and put the reference details last. | [Eleven documented programs](docs/language/) produced the expected native and WASI output. The [agent index](https://blasto.dev/llms.txt) points to short chapters. Tests check the JSON against the compiler. |

## Release lookup

The [0.4.0 rehearsal](https://github.com/blastoinc/blasto/actions/runs/50457386064) reached the WinGet availability check after building the native archives. GitHub returned HTTP 403 on an anonymous release lookup. Both availability checks now use the workflow's built-in read-only access. The [offline test](packaging/windows/test-submit-winget.py) checks that the reader cannot create a branch. The separate submission job still requires `WINGET_TOKEN`.

## Registry guides

Use a [short Cargo guide](packaging/crates/README.md) for the package and keep the GitHub homepage separate. The packaged npm and Cargo instructions point Windows users to the latest signed release. They can outlive the current installer, tags and pending WinGet review. Check both archives before publication. Only the repository and website track the current rollout table.

## Packaging 0.4.0

The [release run](https://github.com/blastoinc/blasto/actions/runs/50458480990) tested the Homebrew formula and pushed its branch. Repository permissions prevented the workflow from opening a PR. We opened [the formula PR](https://github.com/blastoinc/blasto/pull/23) separately and kept the existing permissions. Check individual destinations before retrying any job. Verified the public npm and Cargo versions, both Linux architectures on Docker Hub, and the checksums of all four GitHub downloads. The [WinGet rehearsal](https://github.com/blastoinc/blasto/actions/runs/50458408274) passed. The first catalog review is still pending.

We also ran the [PHP cart](examples/migration/cart.php) through the existing Rust importer. Three items at $5 each produced $15 in the Blasto example. The proposed [parser comparison](PLAN.md#8-convert-existing-projects-and-reuse-their-packages) adds no dependency to this release.

Check each destination independently. The Windows submission now defers a second new-package PR while Microsoft reviews the first. The [guard tests](packaging/windows/test-submit-winget.py) use simulated responses. Check the original submission before rerunning the WinGet channel. The npm package still includes a separate Windows build. Use GitHub downloads for the signed installer.

## From a crash to a draft

Choose a saved provider with `--configured`. Hosted calls can send code and cost money before a GitHub confirmation appears. The [owner guide](docs/language/connect.md) shows the two modes. The local CLI asks for confirmation by default when opening a draft. Crash automation requires an explicit repository, one arithmetic crash and independent tests. Personal repositories on `main` only. The separate owner-run GitHub workflow still defaults to Auto PR when the owner requests a real repair.

[Draft tests](tests/draft.py) simulate GitHub and providers. They check that the wrong owner, revision, prior draft, duplicate attempt, CI or an ordinary wrong answer blocks crash automation. The separate [queue example](examples/alerts/QUEUE.md) previews by default and claims at most one recent incident. A failed attempt consumes the budget. Because alerts contain no user inputs, a human must first check that a test captures the right problem. No production incident, paid model or live draft was used in these checks.

The [cloud input examples](examples/alerts/CLOUD.md) read small filtered batches through provider tools. Direct vendor OAuth and a managed receiver remain future work. Verify account permissions, volume and costs before connecting any production source.

## What uses the cart total?

In the latest source after 0.4.0, run `target/release/blasto doc examples/migration/cart.blasto --affected total`. It finds the direct call from `checkout`, the indirect call from `main`, `GET /cart` and two tests. This is a list of possible uses in one file. Run the tests separately to measure calls.

The [CLI checks](tests/cli.rs) cover cycles, duplicate calls, unrelated routes and a route on the selected function itself. The JSON keeps earlier caller and test entries and adds `direct_callers` and `routes`. A missing field in an older compiler means unknown.

## Finding missing tests

Use Blasto 0.4.0 or later. [Coverage checks](tests/repair.mjs) counted direct and indirect calls on native and WASI builds, including a call on the expected side of a failed test. The skipped branch and `main` added no calls. The [CLI tests](tests/cli.rs) also check that plain tests keep their existing JSON format.

The [suggestion tests](tests/suggest.mjs) used saved replies and two local mock servers. They rejected stale replies, extra fields, incorrect argument types and attempts to inject code. A program that would fail if run still produced suggestions. [Mocked hosted requests](tests/model.mjs) sent only the helper signature as program context. No live model was evaluated. The programmer still needs to choose useful cases and independent expected answers.

## Keep working while a local cart rebuilds

Use the [cart walkthrough](docs/language/migration.md#keep-the-cart-open-while-you-edit) from a checkout after 0.4.0. A bad edit returns $8 in the test. Refreshing the page still gives $15.

- Start with a trusted copy. Type `reload` to check a snapshot. The [preview](examples/migration/cart_dev.py) runs native and WASI tests, builds CGI, compares five totals with PHP, checks four invalid requests and checks the source again before replacing the executable. It never rewrites the file.
- Python holds the local address. Each request calls the compiled Blasto program with just the CGI input it needs. A private folder holds the working executable. There is no model call, HTTP reload route or production deployment.
- The [Linux test](examples/migration/test-cart-dev.py) checks replies during a paused build, after a missing file, pipe, syntax error, failing test, wrong total, invalid input accepted by mistake and a newer save. It verifies that a valid change accepts a wider price range, then loads the repaired cart and sees the original range again.
- The preview requires a working first build. It checks the sample's behavior before switching. It cannot catch every bug or roll back a later failure. Next, let other projects supply independent checks without adding Python to the Blasto server.

## Check one cart in the browser and on the server

The [cart](examples/migration/cart.blasto) reuses the exact helper printed by the PHP importer. The [comparison](examples/migration/cart.py) checks five inputs against the original PHP, a native executable, WASI, the browser build, a standalone HTTP server and local Wrangler. Three $5 items returned $15 everywhere. The empty cart returned zero. The [browser demo](https://blasto.dev/#examples) uses the same source.

The Worker compiler reads the parsed `@GET` declarations and emits one WebAssembly module, a JavaScript adapter, route metadata and a local Wrangler configuration. The adapter validates each request and starts a fresh instance. The compiler generates the route list from the same declarations used by the native server. Tests with the greeting and pricing routes also passed 606 independent prices and malformed request checks. This verifies local behavior only. The experimental service has no public endpoint.

The [repair comparison](examples/migration/#repair-an-imported-cart) deliberately added the price and quantity after import. Three $5 items cost $8. A saved answer that assumed every item cost $5 passed the visible tests but failed for four $4 items. The correct multiplication changed only the helper and preserved a backup. Five totals then matched PHP in the native program, WASI, the browser module in Node.js, Chromium, native HTTP and a newly built local Worker. Both HTTP targets rejected four invalid requests. The check makes no model call.

- Build the browser module from the repaired file. Compare its first function with the PHP import before compiling it. [The shared test](examples/migration/cart-browser.mjs) checks that only `total` is exposed, rejects an unsafe JavaScript number and preserves a large `BigInt` exactly.
- CI runs the generated module in Node.js. Use [`--chromium`](docs/language/migration.md#check-the-repaired-cart-in-a-browser) to run the same checks in a real browser. Playwright supplies only a test page, two scripts and the prebuilt WebAssembly module in memory. It blocks all other page requests. The checkout route and saved replies stay private.
- The pinned PHP container reads this repository’s cart sample through standard input. A private checkout had blocked the container user from reading the file. This avoids a directory mount or a permission change. Keep this check limited to the trusted example.

## First speed measurement

One run of the [pricing benchmark](benchmarks/) compared 6,060,000 calculations per sample over 101 samples on a shared AMD EPYC 9V74 Linux x64 host with Rust 1.88.0. The median was **7.36 ms for generated Blasto code** and **7.05 ms for handwritten Rust**. Both used the same Rust compiler, driver and optimization settings. The numbers include the loop and checksum work. They exclude compilation, startup and model calls.

Repeat with `python3 benchmarks/pricing.py --samples 101 --json`. Timing varies with host load. This small arithmetic workload says little about application speed, memory use or model efficiency.

## Hosted suggestions with local checks

The preview can contact [OpenAI, Anthropic or Google Gemini](docs/language/fix.md#use-a-hosted-model) without a local model server. This requires `--remote`, a model ID and a provider key. The selected calculation, signature and public examples can include sensitive values. Inspect them before authorizing an API request. Generation sends the direct examples for the selected helper. Repair sends one failing direct example. Each command allows at most one request. The API may charge for it.

[Adapter tests](tests/model.mjs) and [CLI checks](tests/remote.mjs) use synthetic responses. They check provider selection, key handling, output validation, refusals, error handling and clean programs that skip the request. These automated tests use no provider accounts. The separate owner-run trials below tested one real hosted provider and a model running locally on GitHub.

[Extra tests](tests/hidden.mjs) stay outside the model request. A proposed calculation passed the three public shopping cart examples but failed for a cart with four items. Blasto refused to save it. Tests also cover a changed test file, invalid examples, and preservation of the original and its backup. The sample tests in GitHub are public. Real evaluation cases should be stored separately.

## Owner-only example checks

[GitHub Actions setup](docs/GITHUB_ACTIONS.md) describes the manual `Test Blasto examples` workflow. Only the repository owner can run the jobs on `main`. The workflow checks the original and rerun actors. Tests alone never request a key or model. A separate choice allows one proposal after a failure. Hosted credentials belong in `blasto-models`. The [Windows signing environment](packaging/windows/SIGNING.md#connect-an-existing-public-trust-profile) is separate.

The [CI step](.github/workflows/build.yml) checked 15 assertions in five examples on native and WASI. [Workflow tests](.github/scripts/test-repair.py) covered a passing suite, a failing calculation on `main`, unrelated failures, forks, public PRs and target disagreements. Only eligible failures on `main` expose the repair link. The manual picker labels the real examples `WORKS` and the deliberately broken demo `BROKEN`. Synthetic replies verified a cart fix in a temporary copy, rejected a proposal that failed the extra example and produced a patch for a deliberately broken copy of the tickets example. The working example failure stayed red. The tests never edited the checkout. The owner’s [test-only result](https://github.com/blastoinc/blasto/actions/runs/50449103694) passed 15 checks per target and skipped model jobs. In separate owner trials, [Qwen on the runner](https://github.com/blastoinc/blasto/actions/runs/50449173345) and [Claude](https://github.com/blastoinc/blasto/actions/runs/50449292832) each corrected the $8 cart to $15. Both suggestions passed three visible tests and one extra test on both targets. This is evidence for one calculation. It does not establish a general success rate or compare model cost.

### Drafts for real failures

The [manual workflow](docs/GITHUB_ACTIONS.md#open-a-draft-pr-for-a-real-regression) runs tests by default. After the owner selects **Try a fix**, Auto PR is on by default for the first eligible real failure. Public PRs can report failures but cannot request a repair. It rechecks a revision-bound reply without model keys on a fresh runner. Only the last job can write to GitHub. It accepts one calculation in the expected helper, requires the tested main commit and creates a new branch. The original failure stays red. The demo cannot create a draft. The workflow never merges or deploys a change.

[Local checks](.github/scripts/test-repair.py) verified the handoff without a second model request and blocked stale, misdirected, malformed and failing suggestions. [Simulated GitHub tests](.github/scripts/test-repair-pr.py) covered a draft, a moved branch, conflicting refs, unauthorized actors, unrelated edits and a link for manual submission. Live draft creation awaits a real regression. The integration cannot inspect the repository-wide Actions PR creation setting. Review every draft and wait for CI and Codex.

[Model setup](docs/GITHUB_ACTIONS.md#use-the-setup-script) offers editable suggestions for small hosted models. A [simulated GitHub CLI](.github/test-blasto-setup.py) verified creation of a restricted environment, separate variables and secrets, preservation of existing values, and refusal of a wildcard policy. No real API keys or GitHub settings were used for that test.

## Windows signing rehearsal

The [standalone signing workflow](packaging/windows/SIGNING.md#test-one-signature-without-making-a-release) can check one executable from the reviewed main commit without a matching release tag. This test uses the protected environment, verifies the expected individual publisher, signature and timestamp, then discards the executable. The release route keeps the separate MSI checks. A successful unsigned build alone does not establish access to Azure.

The [signing trial](https://github.com/blastoinc/blasto/actions/runs/50448166112) built the executable. The first two attempts stopped during Azure login. After the [app access checks](packaging/windows/SIGNING.md#azure-reports-no-subscriptions-found), [attempt 3](https://github.com/blastoinc/blasto/actions/runs/50448166112/attempts/3) signed and timestamped one EXE, verified Windows trust and the expected publisher, and discarded the signed file. The trial published nothing. The [migration script](.github/Blasto-Move-Azure.py) can narrow six repository variables to the protected signing environment. It grants no Azure access. [Simulated tests](.github/test-move-azure.py) covered preview, conflicting values, incomplete copies, changes before deletion and reruns. Live settings require the owner’s GitHub CLI access.

The [first combined run](https://github.com/blastoinc/blasto/actions/runs/50450911099) received all six variables, but the publisher value was empty on both attempts. It stopped before signing. The [caller](.github/workflows/release.yml) now passes the repository publisher as a distinct fallback to signing and WinGet. Each protected job prefers its own environment secret and checks the exact name. Workflow lint and a simulated selection check cover this change. The [successful run](https://github.com/blastoinc/blasto/actions/runs/50451595545) signed and tested version 0.3.0. Both public downloads matched the published SHA-256 checksums.

### Windows signing and WinGet controls

Manual Windows signing and WinGet validation and submission require the owner on the main branch for both the original run and any rerun. Preserve the branch policy and the Azure environment identity. Old workflow reruns retain the original code for 30 days. The repository collaborator check found only the owner with push access. [Keep access restricted](packaging/windows/SIGNING.md#protect-github-access) during that window or retain an owner reviewer. PR and model approvals stay separate.

[WinGet validation](https://github.com/blastoinc/blasto/actions/runs/50451882520) passed the public file and publisher checks but rejected the lowercase type in the schema URL. The generator now uses `defaultLocale` in both places. The [next run](https://github.com/blastoinc/blasto/actions/runs/50454072199) passed that step without a reviewer prompt. WinGet 1.11.510 warned about all three 1.28.0 URLs. Use a common schema version of 1.10.0 from that client, and keep warnings blocking. The signed bytes stay unchanged. Microsoft’s catalog review is a separate step.

### Windows-only downloads

Use [Release Blasto](packaging/release/README.md) with the `windows` channel to ship just the signed Windows compiler, installer and checksums. Approval exposes certificate details publicly. The job preserves existing releases, verifies the asset names and SHA-256 digests, and leaves other registries alone. A separate WinGet check must install these exact public bytes before submission. The standalone EXE trial alone cannot establish installer or registry support.

## Local hotfix experiment

The [terminal trial](docs/language/web.md#try-a-fix-on-your-computer) is a local experiment in 0.4.0. It starts a new loopback server with the original and proposed routes. It checks the saved reply against the exact source, requires a reproducible direct failure, checks extra tests on both targets and leaves the source untouched. Only an interactive operator can approve a trial or promote the change. A separate thread reads terminal commands. No approval endpoint exists.

The [Linux terminal tests](tests/hotfix.py) use a real pseudo-terminal, local HTTP requests and saved replies. They cover an extra test catching a shortcut, invalid requests, unrelated routes, the twentieth request, early promotion, manual rollback and an overflow after promotion. The original can still be wrong, and a successful response can be wrong too. Keep this out of production. This trial neither deploys a patch nor makes a model request.

## From a failure to a test

**Latest development checkout only.** Native servers can report a panic, three consecutive HTTP 500 replies or a slow calculation on stderr with `--watch-ms`. This is opt-in. The server needs no model, Node.js or network exporter. Dispatch timing excludes network time. Each handler emits at most ten reports of each kind per one-minute window. [Alert intake](examples/alerts/) runs separately on Linux or macOS with Node.js 22+. It accepts one operator-selected service, handler and exact revision. It stores up to three incident files per mapping. Production webhooks need an external HTTPS proxy and a private bearer token.

The [browser example](examples/browser-repair/) works on a disposable copy. It needs the same numeric error on both targets. A separate candidate must pass the original browser check before anyone accepts it. The default checks use a saved reply. The optional local model receives only a repair request. Neither example changes the deployed application.

Verified with synthetic local OTLP, New Relic and Datadog requests, replay and rejection checks, a watched standalone server and a local hotfix trial. In headless Chromium the original button returned three seats and the candidate returned four. CI runs the offline bridge checks without a browser. Real vendor accounts and a production proxy remain untested.

## Before merging

Use the [PR checklist](AGENTS.md#use-a-pull-request-for-every-change) for every change, including website and formula updates. A green build alone does not settle review feedback. Check the latest commit, every conversation and the final review status. Keep release approval separate.

The [GitHub ruleset](https://github.com/blastoinc/blasto/settings/rules/29965230) requires a PR, resolved conversations and the Linux, macOS, Windows and packaging checks on `main`. The API reported an empty bypass list. [CodeQL](https://github.com/blastoinc/blasto/actions/runs/50445521635) completed its initial analyses. An administrator can inspect the remaining security settings with `python3 .github/Blasto-GitHub.py` from a checkout using their own GitHub CLI login. This integration cannot confirm the private Dependabot or secret protection settings. Review the output before using `--apply` to configure missing protections. The script checks each change separately. Review any partial failures in GitHub settings. This is a manual administration tool. CI never receives an admin credential.

## Introducing Blasto

The GitHub README and [blasto.dev](https://blasto.dev/#walkthrough) follow one missing seat from a failed check through a suggested change, tests, a draft PR and a release decision. It is an illustration of the owner workflow. The live cart demo stays separate. The banner and social preview use the site’s original processor illustration. The installation guide lists Windows downloads separately so readers can choose a version that supports the example.

## Website demo safeguards

The browser runner starts one worker with a fixed program embedded at build time. The worker checks the module hash and rejects messages containing executable bytes. Tests checked all three native results, input limits, output exactly at and above 4 KiB, cancellation of a stalled worker and recovery. Local Chromium checks on phone and desktop layouts confirmed a responsive page during a stalled run, refusal of mismatched bytes and literal display of HTML-like names. The worker policy blocks network requests. WebAssembly gets a fixed 4 MiB of linear memory. Developer tools can still download the public code. These restrictions apply only to reviewed demos on the site.

## Isolated verification

The [cart walkthrough](docs/language/sdk.md#reproduce-the-bug-before-asking-for-a-fix) adds two offline steps to SDK builds after 0.4.0. First, `replay --isolate` returns the failed example, current formula and revision. Then `--reply` checks one saved answer in a new container. A request describes a failure. Only a verified reply has `ok: true`. Both leave the project alone.

- Keep the existing bounded input format. Send only the selected source on the first run. After the worker confirms its limits, a second run can also receive a reply. Neither run accepts hidden tests, model credentials or permission to edit files. Review the returned example and expression before sharing them.
- [Worker tests](tests/isolated.mjs) cover missing function names, extra flags and unexpected input bytes. The [SDK acceptance check](packaging/sdk/test.py) compares the exact JSON and rejects an old revision, an incorrect constant, an extra test and a print call. It also checks that the source and saved answer stay unchanged.
- [The Linux SDK run](https://github.com/blastoinc/blasto/actions/runs/50478200890) passed the isolated request, reply and rejection cases.

### Read the report before asking a model

[Use `propose`](docs/language/repair.md#ask-for-a-suggestion-between-two-checks) between the two checks. Only this command uses a model. It asks one local Ollama or OpenAI-compatible endpoint. It parses the selected file and compares the report with its revision, signature, formula and direct integer test. It checks the source and report again before returning a suggestion.

- Keep the response in the saved reply format. A valid formula can still be wrong. The [loopback test](tests/propose.mjs) accepts `15` as a proposal, then rejects it during replay. Only Node.js is on the proposal command's search path. Neither the compiler toolchain nor Docker is needed for that step.
- Test both providers with simulated responses. Check the exact fields sent, reject a changed source or report, and refuse a stale revision or an unrelated example before contacting the model. A report can misstate the observed result. Review it and require independent verification. Only use a trusted local endpoint.
- Serde and serde_json were already locked for build tools. The compiler now uses them directly to read the report and reject duplicate or extra fields. The dependency versions and registry releases are unchanged.
- Keep hosted requests, automatic file edits and PR creation outside this command. Live model quality and support for more kinds of examples remain open.

The optional Linux x64 SDK can run tests and verify a saved fix or generated expression with `--isolate`, including extra cases from `--hidden-tests`. A local Docker container gets a read-only toolchain, a temporary workspace and no external network. Its first job is to verify the kernel limits. A successful handshake permits the CLI to send the selected inputs. The worker has no route to apply changes or call a model. [Setup and limits](docs/language/sdk.md#check-a-fix-in-docker) explain the requirements.

The development machine's Docker engine cannot enforce CPU limits. The command correctly stopped before sending the source. The [Linux runner](https://github.com/blastoinc/blasto/actions/runs/50445445463) passed native and WASI tests, checked the saved cart fix and rejected a regression. The [SDK workflow](.github/workflows/sdk.yml) also checks generated code and additional cases. These checks do not establish safety for arbitrary hostile programs. Docker, the SDK and the host kernel remain trusted.

## Run the cart from assembly

[The Linux check](tests/assembly.py) uses two programs. The cart reads the price and quantity at runtime. The discount example has fixed inputs. On x86-64 Linux with Rust 1.88.0, the optimized cart uses `imull` for the total. The discount program already contains the two answers. Timing the latter would mostly measure startup and printing.

- Use `cc` to assemble the emitted text and `ar` to package each object. A small Rust file with no entry point lets `rustc` link the existing program with the matching standard library. The ordinary native and WASI builds are separate checks.
- The three builds agreed on 100 orders, including 65,535 × 65,535, and both discount results. They rejected the same 9 invalid commands with matching output, error text and exit status. This is evidence of correct execution on this host. It does not measure speed.
- The optional `--cross` check looks for ARM64 instructions and a RISC-V architecture attribute in fresh listings. The Linux workflow runs it with the matching Rust targets installed. Next, test object files, linking and execution for each additional system. The offline SDK has a smaller target set.

## Check 50 repairs offline

In the latest checkout after 0.4.0, [the repair benchmark](benchmarks/README.md#check-50-repairs-offline) runs ten small tasks with five mistakes each. One example asks how much three $7 items cost. The first test accepts both `21` and `price * count`. A different order separates them.

- On Linux x64 with Rust 1.88.0 and Node 24, `replay` reproduced all 50 failures. With three extra tests per task, `fix` rejected all 50 constant answers with `hidden_regression` and verified all 50 correct formulas on native and WASI builds. The checker left the sources alone.
- Export only the program and public replay report. Use an opaque folder name so the bug label stays out of the prompt. In a separate five-case run, the scorer distinguished a valid answer, a missing file, malformed JSON, a stale revision and a shortcut. All five stayed in the count.
- These checks use known answers. Ten tasks with small variations cannot measure model quality. Anyone can read the extra cases in this repository. Keep agents away from the benchmark code during a trial. Next, supply complete requirements and record model usage and costs for each attempt. No paid calls were made.

## Blasto Bug Rush

The [Roblox Studio prompt](examples/roblox/) turns the test and review loop into a theme park game. Its [seat calculation](examples/roblox/seats.blasto) prints 6 and passed both tests on native Linux and WASI. The prompt calls for approved choices and server-side checks in Luau. No Roblox place was built or tested.

## Design questions to review

The [brainstorm](BRAINSTORM.md) separates 0.4.0 source behavior from experiments and future designs. It records the Restless product pages consulted, the error sources under consideration and decisions about permissions, retention and human review. The source review used public documentation. No Restless service, private logs or external account was connected.

## Next work in the plan

- [Keep syntax small](PLAN.md#keep-the-language-small). Prioritize collections, loops and simple conditions. Namespaces and records should remove ambiguity in larger projects. Introduce traits only for a concrete need. Test any change on both targets and keep the first program short.

- Review how to separate a live model server from the worker before using third-party programs.
- Measure how often local models solve new problems against tests they never see. Compare one-expression repairs with longer rewrites, including all retries and model costs.
- Generalize the local cart preview beyond one example. Add PHP fixtures for unsupported cases and document mismatches.
- Keep the [phase acceptance tests](PLAN.md#6-build-sequence-and-acceptance-criteria) for ownership, collections, safe concurrency, package imports and multi-architecture deployment open.

[Engineering plan](PLAN.md) · [Language goals](GOALS.md) · Site build and checks

## Concurrent test folders

[Windows CI](https://github.com/blastoinc/blasto/actions/runs/50729459983/job/156539748678) reported that a temporary directory already existed during a project notes test. Two threads can share the same process ID and clock reading. The compiler now tries up to 64 names and only uses a directory it created. Other errors return immediately.

On Linux, eight threads sharing one reading of the system clock got separate folders and left the first folder intact. This passed 100 consecutive runs. All 173 compiler unit tests passed with eight test threads. The project notes and limits are unchanged.

## Coordinate parallel work

[Project instructions](AGENTS.md#run-independent-work-in-parallel) now assign independent tasks to separate branches. When Cloud tasks cannot start, the owner gets a prompt for each open task. The coordinating session checks shared documentation and the combined result before handoff. These instructions leave the CLI, website and release process unchanged.

## Check application behavior with Blasto Spec

Two guests arrive at a five-seat pottery class. The teacher expects three seats left. The [Spec source preview](spec/README.md) keeps that decision separate from what each program returned. The checker runs offline. Only the independently selected runner executes the example. A match covers the recorded cases and cannot establish who ran a program or when.

- Legacy version 1 reports check only IDs and answers. Version 2 plans omit answers and measured reports record the exact arguments, ranges and target. Version 3 adds a missing price, distinct from zero. The migration check compares two programs against the same decisions. A separate trusted baseline exposes changes to the decisions themselves.
- The version 4 experiment records each action, state and output. Python and JavaScript agreed on the class and cart. A broken Undo failed before reset and a lost free sample failed even though the price stayed zero. The [optional offline page check](spec/README.md#check-the-offline-pottery-page) also matched the two class scenarios on the Blasto preview. Rebuilding with a broken button exposed the same Undo failure. A hidden status now stops measurement. The original class baseline is unchanged.
- Run `node --test spec/test.mjs` with Node 24 and Python 3.11+ with SQLite. The tests caught stale arguments, incomplete reports, contradictory examples and shared mistakes. A read-only lookup of synthetic SQLite history agreed with Python on three items. No customer database, model or hosted service was used.
- In [the last table exercise](spec/README.md#did-both-versions-miss-the-last-table), native and WASI both missed the confirmation. Both checkers flagged each target independently. A missing, stale or out-of-range report skipped only that target’s three confirmation examples. The separate build failure stayed visible. These synthetic reports cannot establish that a booking took place.
- [Swapping confirmation files](spec/README.md#what-if-the-confirmation-files-get-swapped) skipped all six examples. Restoring one file brought back only that target’s results. Both checkers kept the separate Reserve and test build failures visible in either command order. The tests use synthetic reports and leave the rules unchanged.
- [One stale Reserve report](spec/README.md#what-if-one-reserve-report-is-stale) skipped four examples. The other target still failed `unchecked` and the separate build failed `pending`. Correcting the input exposed the hidden link in `ready`. Both checkers matched the individual results in either order with synthetic reports.
- [POST and HEAD](spec/README.md#what-if-post-and-head-trade-places) both returned 405 in the sample. Swapping their request numbers skipped all four greetings. Restoring the numbers exposed the failed `override` while the cart still failed `free`. Both checkers matched the individual checks in either order. Group summaries omitted paths, inputs and answers.
- [Two greeting reports](spec/README.md#which-greeting-report-failed) used the same Worker target. The first still failed `override` when stale request numbers skipped all four examples in the second. Fixing the numbers revealed a separate `visit` failure. Both checkers kept the synthetic reports in command order without showing file paths.
- Keep the fifth arrival, rounding, full discount and catalog outage questions open. Review the action format with the other workstreams before adoption. Current checks rely on a trusted runner and baseline. They cannot approve rules or prove how every input behaves.
