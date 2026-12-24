# Quick start

Three guests pay $5 each for a tour. Their guide rides free. Your booking app should charge **$15** and reserve **four seats** on the bus. If you reserve one seat per paid ticket, the guide has nowhere to sit.

Start with the price. Save this Blasto program as `main.blasto`. Give it the price of one ticket and the number of paying guests. It prints the total.

```blasto
function total(price: u32, quantity: u32): u32 {
    return price * quantity;
}

function main(price: u32, quantity: u32): void {
    console.log(total(price, quantity));
}
```

```output
15
```

`main` runs first. It gets `5` and `3` from the command line. Both are whole numbers, so we use `u32`. The `total` function multiplies them and returns a number. `console.log` prints it. The word `void` means `main` has no value to return.

## Run your first file

Install [Rust](https://rustup.rs/) 1.88+, C build tools and a native linker. Use [a Blasto 0.5.0 package](https://github.com/blastoinc/blasto#get-blasto) or [build from source](https://github.com/blastoinc/blasto#install-from-source). Open a terminal in the folder containing `main.blasto`. Check the version first. Blasto 0.4.0 uses earlier syntax and cannot run these examples.

```sh
blasto --version
blasto doctor
blasto check main.blasto --json
blasto run main.blasto -- 5 3
```

`doctor` checks your tools. A successful check prints `{"ok":true}`. The last command prints `15`. The two values after `--` go to `main` in order. Change the quantity to `4` and run it again. You should see `20`. For examples that use `target/release/blasto`, check that your installed version supports the same commands.

To catch a pricing mistake after an edit, add `test(total(5, 3) === 15);` between the functions and run `blasto test main.blasto`. You should see `1 passed, 0 failed`. Now [check the seat count](../EXAMPLE_TESTS.md) for all four riders, including the guide.

You can use the **Blasto** language on its own to [test a saved fix on a copy](fix.md#check-a-browser-failure).

Need prices with a fraction, a count for each name or a choice between a few cases? The source preview adds [more kinds of values](types.md).

Two optional source previews after 0.5.0 show [how the three projects fit together](https://github.com/blastoinc/blasto/blob/main/GOALS.md#how-the-three-projects-fit-together). **Blasto AI** uses saved suggestions to raise questions about missing cases. For a tour, an assistant could ask “Does the guide need a seat?” You decide the rule. With **Blasto Spec**, you can record examples and check saved results against them. Each passing check covers only the case you wrote down.

## Try the website examples

[Run a cart](https://blasto.dev/blasto/#examples) and change the quantity. Inputs stay in your browser. The page can run only the three prebuilt examples. You can download the programs and their source. Keep credentials and private data out of them.

Each example runs in a separate Web Worker. Blasto gives the example its inputs and a way to print text. The WebAssembly program gets no access to the page, network, cookies or files. The browser stops the worker if it takes longer than two seconds. These limits apply to the website demos. Your own WebAssembly host controls the permissions it grants.

For a server example, [run the live greeting](https://blasto.dev/cloudflare/). A Cloudflare Worker runs the Blasto function on each request. The browser uses JavaScript to display the answer.

Want your own web page to show **Two rows** for five guests? The [browser example](https://github.com/blastoinc/blasto/tree/main/examples/browser) lets JavaScript call `shop.seating(5)` on the visitor’s device. Follow **Call Blasto from JavaScript** in the [compiler guide](cli.md) to build the two files with `--emit=browser`.

On shared hosting, you can use [CGI](https://github.com/blastoinc/blasto/tree/main/examples/browser/cgi) with `--emit=cgi`. If your hosting plan allows native CGI programs, the web server can run the ticket price calculation for each request without giving you administrator access.

## Where can I run it?

**Blasto 0.5.0 uses TypeScript-style syntax.** The compiler checks your `.blasto` file and turns it into safe Rust. Rust builds a native app or WebAssembly. A native app runs without Node.js or an AI account. The [Linux x64 offline SDK](sdk.md) bundles the tools for its own compiler version.

You just ran a command-line program. You can also [package a program in Docker](https://github.com/blastoinc/blasto/tree/main/examples/docker) or [start a web server](web.md#start-the-server). The [project goals](https://github.com/blastoinc/blasto/blob/main/GOALS.md#one-codebase-optimized-for-each-target) cover phone apps and embedded devices, which are still planned.

## Try typed inputs

A guest list checks whether a group can fit. Four seats fit three guests, so the program prints `Alex`.

```sh
target/release/blasto run examples/gate.blasto -- Alex 4 3
```

Read the [syntax](syntax.md) and [compiler commands](cli.md). Other guides cover [function docs](documentation.md), [local HTTP routes](web.md), [PHP import](migration.md), [tests and replay](repair.md), [local fixes](fix.md), [code generation](generation.md) and [a local Worker](worker.md).

## Make a short list in HTML

A single line of HTML can repeat for each shop in a list. Try [shops.blasto](https://github.com/blastoinc/blasto/blob/main/examples/shops.blasto) from the repository root. The first build needs a C compiler and downloads the project’s dependencies.

```sh
cargo build --release --locked
target/release/blasto check examples/shops.blasto
target/release/blasto run examples/shops.blasto
```

Use `html.template` for text in HTML in any `.blasto` file. You need no template import or extra flag. Look for two list items. The first says `Tea &amp; Cake` in the HTML so the browser shows **Tea & Cake**. Add a third shop to `shops` and run the file again. See **HTML templates** in the [syntax guide](syntax.md).

## Count a guest list

A guest list arrives as one line of text. [Split the names](syntax.md#split-text-into-a-list) and [pass the list to a function](syntax.md#pass-a-list-to-a-function). This [program](https://github.com/blastoinc/blasto/blob/main/examples/guests.blasto) skips blank names and prints `3`.

```sh
printf '%s\n' 'Sam, Lee, Jo' | target/release/blasto examples/guests.blasto
```

Run `target/release/blasto doc --builtins` for [examples of each library function](cli.md#look-up-library-functions). For modules, run `target/release/blasto doc --stdlib`. The [generated reference](generated.md) rebuilds the HTML, Markdown and JSON bundle. See the [compact grammar](syntax.md#compact-grammar) to check a spelling.

## Group related functions

Run `target/release/blasto examples/totals.blasto`. It shows the price before and after delivery. [Namespaces](https://github.com/blastoinc/blasto/blob/main/docs/language/syntax.md#group-helpers-with-namespaces) let both functions use the name `total` in a single file.

## Give an item a name and price

[Two menu items](https://github.com/blastoinc/blasto/blob/main/examples/products.blasto) form a list of records. Run `target/release/blasto examples/products.blasto` for the total or `target/release/blasto doc examples/products.blasto` to see the fields.

## Check off the milk

Run `target/release/blasto examples/groceries.blasto`. [Handle a damaged list](https://github.com/blastoinc/blasto/blob/main/examples/first-item.blasto) with `if (const …)`. The same check lets a [menu](https://github.com/blastoinc/blasto/blob/main/examples/menu.blasto) handle a missing item. [Reopen a saved list](https://github.com/blastoinc/blasto/blob/main/examples/reload.blasto) with `JSON.parse`, [read a file](cli.md) with `@stdin` or start an empty [shopping list](https://github.com/blastoinc/blasto/blob/main/examples/groceries.blasto). Add two cartons of milk, check off the second and remove the first. The program prints `true` because the remaining carton is checked off.

In the same checkout, run `target/release/blasto examples/remove-item.blasto`. [Try to remove a second item](syntax.md#keep-the-list-after-a-failed-edit) when there is only one. The program explains why it couldn’t do that and shows the unchanged list.

## Turn a test into a game

[Blasto Bug Rush](https://github.com/blastoinc/blasto/tree/main/examples/roblox) is a prompt for Roblox Studio. Fix a roller coaster by choosing how to count its seats. The example includes two tests you can run in Blasto. Roblox uses Luau to run the ride.

With a source build after 0.5.0, [read one ticket from JSON](syntax.md#read-one-ticket-from-json). The first ticket shows `Seat 7`. The second has no seat number, so the program prints `Check your ticket.`

## Ask a web service

**Source preview.** Your menu may live on another server. With a source build, `get(url)` from `blasto:http` fetches it as text. It can also send [forms and photos](http.md#send-a-photo) and [try again](http.md#try-again) when a service is busy. [Read a menu from your own computer](http.md) first, then see what else is in the [standard library](stdlib.md).

## Save data in a database

**Source preview.** Keep the menu in a database so you can change it without editing the program. With a source build, [`blasto:sql`](sql.md) works with PostgreSQL, MySQL and SQLite. On Cloudflare Workers it uses D1. Save [two changes together](sql.md#change-two-things-together) so neither happens alone. [`blasto:mongodb`](mongodb.md) saves and finds documents in MongoDB. [`blasto:postgres`](postgres.md) and [`blasto:mysql`](mysql.md) talk to those databases directly on a native computer, and through a REST gateway in a Worker.

## Remember an answer for later

**Source preview.** Some answers take a while to work out. Save one and use it again. With a source build, [`blasto:redis`](redis.md) saves text in Redis, or in Workers KV on Cloudflare. [`blasto:memcached`](memcached.md) uses Memcached from a native program or server.

## Use a cloud account

**Source preview.** Your files or passwords may already live with a cloud provider. With a source build, [`blasto:aws`](aws.md) saves text in Amazon S3, sends messages with SQS and reads secrets. [`blasto:gcp`](gcp.md) does the same with Google Cloud and [`blasto:azure`](azure.md) with Azure. [`blasto:digitalocean`](digitalocean.md) saves text in Spaces and calls the DigitalOcean API. These four work in native programs and servers.

[`blasto:cloudflare`](cloudflare.md) saves text in R2 or Workers KV and calls the Cloudflare API. It works in native programs and servers, and in Cloudflare Workers.

**Source preview.** You can also send a message with [`blasto:kafka`](kafka.md), [`blasto:rabbitmq`](rabbitmq.md) or [`blasto:sqs`](sqs.md), keep a file in [`blasto:s3`](s3.md) or [`blasto:r2`](r2.md), look up a user with [`blasto:supabase`](supabase.md), [`blasto:firebase`](firebase.md), [`blasto:auth0`](auth0.md) or [`blasto:clerk`](clerk.md), or report a problem with [`blasto:datadog`](datadog.md), [`blasto:sentry`](sentry.md) or [`blasto:pagerduty`](pagerduty.md). Native programs use the matching Rust package or REST API. Workers use REST or a binding.

## Keep files online

**Source preview.** Your menu may be a file that other people open too. With a source build, [`blasto:bunny`](bunny.md) saves text files in Bunny Storage, [`blasto:dropbox`](dropbox.md) uses Dropbox and [`blasto:gdrive`](gdrive.md) uses Google Drive. All three work in native programs, servers and Cloudflare Workers.

## Read the inbox and send a reply

**Source preview.** A café may already keep orders in Gmail or Outlook. With a source build, [`blasto:gmail`](gmail.md) lists today's messages, saves a draft and sends a reply. The same inbox jobs work with [`blasto:outlook`](outlook.md) and [`blasto:fastmail`](fastmail.md). [`blasto:imap`](imap.md) reads a mailbox on your own server, and [`blasto:smtp`](smtp.md) delivers the message. REST mail works in native programs, servers and Cloudflare Workers. IMAP and SMTP work in native programs and servers.

## Call a web service you already use

**Source preview.** Your cafe may already keep tickets, payments, deliveries or the weather in another service. With a source build, the [web service modules](sdks.md) call those APIs through the same client as `blasto:http`. A native program and a Cloudflare Worker send the same request. Keep each key in an environment variable.

## Call a payment, message or AI service

**Source preview.** Your café may already take cards with Stripe, send texts with Twilio or ask a model for a reply. With a source build, [`blasto:stripe`](services.md) and the other [service modules](services.md#choose-a-module) call those services. They work in native programs, servers and Cloudflare Workers.

## Use files, dates and text

**Source preview.** Everyday jobs have modules too. With a source build, `blasto:fs` saves a menu in a file and `blasto:time` tells you which day it is. Others read settings, JSON and web addresses, search text or make it smaller. `blasto:process` runs another program and `blasto:sync` counts visits to a server. [Save your first file](core-modules.md), then pick what you need. Most of them also work on Cloudflare Workers.

## Keep a note private

**Source preview.** A customer’s note should stay between you and them. With a source build, [`blasto:crypto`](crypto.md) locks text with a key, protects passwords and makes values nobody can guess.

**Source preview.** Someone may have already written the code you need. With a source build, you can [use a Rust package or a few lines of Rust](rust-interop.md) inside a Blasto program.

## How Blasto started

Over dinner, Chris Muench’s friend Charlie suggested he build a programming language. That became Blasto. Later, Slack conversations with [Serhii Antifieiev](https://github.com/serhii-antifieiev) helped Chris see why the project needed more than a language.

Take the first program in this guide. Adding the price and quantity would still compile, but three $5 tickets would cost $8. A test that expects $15 catches the mistake. Keeping decisions like this with the app is the idea behind Blasto Spec. [Read Chris’s story](https://blasto.dev/blasto/#story).

## Before generating code

For a small local model, try [the short writing guide](https://blasto.dev/llms-short.txt) and [the offline command](cli.md#give-a-small-model-a-writing-guide). For text or reading tasks, [pick a focused guide](cli.md#pick-a-guide-for-a-specific-task). Always run tests on trusted code to check the result.

- Use Blasto 0.5.0 for these examples. Check the version with `blasto --version`.
- For AI assistance, see [model setup and draft PRs](connect.md), [helper coverage](cli.md) and [test suggestions](fix.md). Check `target/release/blasto --help` for `suggest-tests`. Treat a suggested input as a question. Determine the answer from the requirements.
- Start with a UTF-8 `.blasto` file with one `main`. Use `console.log` in `main`. Give helpers typed inputs and a result type. Use `return` and a semicolon to give back the answer.
- Blasto supports [fixed and growable lists, counted loops and combined conditions](syntax.md). Run `target/release/blasto check examples/affordable.blasto` to check for direct list loops and `if` blocks. You can also use `while`, `break` and `continue`. Use `test --doc` to run [examples in comments](../EXAMPLE_TESTS.md).
- Use `import php` with `--list` to [find PHP functions](migration.md). See the syntax guide for [JSON, text and HTML](syntax.md). The first source build needs a C compiler and downloads locked dependencies.
- Use integers, strings and booleans. With a source build you can [import a local calculation](syntax.md#import-a-local-calculation). With a source build you can also [call a web service](http.md), [use a SQL database](sql.md), [use MongoDB](mongodb.md), [PostgreSQL](postgres.md) or [MySQL](mysql.md), save text in [Redis](redis.md) or [Memcached](memcached.md), send a message with [Kafka](kafka.md), [RabbitMQ](rabbitmq.md) or [SQS](sqs.md), [encrypt text](crypto.md), use [AWS](aws.md), [Google Cloud](gcp.md), [Azure](azure.md), [DigitalOcean](digitalocean.md), [Cloudflare](cloudflare.md), [S3](s3.md), [R2](r2.md), [Bunny](bunny.md), [Dropbox](dropbox.md), [Google Drive](gdrive.md), [Gmail](gmail.md) or [Outlook](outlook.md), sign in with [Supabase](supabase.md), [Firebase](firebase.md), [Auth0](auth0.md) or [Clerk](clerk.md), report a problem with [Datadog](datadog.md), [Sentry](sentry.md) or [PagerDuty](pagerduty.md), call a [web service module](sdks.md) such as OpenWeather, or use a [payment, message or AI service](services.md), or work with [files, dates and text](core-modules.md) through the [standard library](stdlib.md). You can also [use Rust crates and Rust code](rust-interop.md). User-defined async functions remain unavailable.

- Use integers, strings and booleans. With a source build you can [import a local calculation](syntax.md#import-a-local-calculation). With a source build you can also [call a web service](http.md), [use a SQL database](sql.md), [use MongoDB](mongodb.md), [PostgreSQL](postgres.md) or [MySQL](mysql.md), save text in [Redis](redis.md) or [Memcached](memcached.md), send a message with [Kafka](kafka.md), [RabbitMQ](rabbitmq.md) or [SQS](sqs.md), [encrypt text](crypto.md), use [AWS](aws.md), [Google Cloud](gcp.md), [Azure](azure.md), [DigitalOcean](digitalocean.md), [Cloudflare](cloudflare.md), [S3](s3.md), [R2](r2.md), [Bunny](bunny.md), [Dropbox](dropbox.md) or [Google Drive](gdrive.md), sign in with [Supabase](supabase.md), [Firebase](firebase.md), [Auth0](auth0.md) or [Clerk](clerk.md), report a problem with [Datadog](datadog.md), [Sentry](sentry.md) or [PagerDuty](pagerduty.md), call a [web service module](sdks.md) such as OpenWeather, or use a [payment, message or AI service](services.md), or work with [files, dates and text](core-modules.md) through the [standard library](stdlib.md). You can also [use Rust crates and Rust code](rust-interop.md). User-defined async functions remain unavailable.

- Prefer saved replies for offline verification. Use `--remote` or a hosted `--configured` choice only with permission to share the selected code and incur API charges. Keep extra examples local with `--hidden-tests`.
- Run `blasto check main.blasto --json`, fix the first error and check again. Blasto can [suggest an edit](cli.md#preview-a-compiler-suggestion) without calling AI. Add `--save-as fixed.blasto` to `check --json --suggest` to [save a checked copy](cli.md#save-a-suggested-fix). Run trusted code and compare its output with the expected result. The [complete guide](https://blasto.dev/llms-full.txt) is available in one request.
