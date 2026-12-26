# <img src="https://blasto.dev/mark.svg" alt="" width="34"> Blasto

<p align="center">
  <strong><a href="https://blasto.dev/blasto/#examples">Try it in your browser</a></strong> ·
  <a href="#get-blasto">Install Blasto</a> ·
  <a href="docs/language/">Read the docs</a> ·
  <a href="https://blasto.dev/llms.txt">For coding agents</a> ·
  <a href="GOALS.md">Our vision</a> ·
  <a href="https://blasto.dev/blasto-vision.pdf">One-page PDF</a> ·
  <strong><a href="docs/presentations/blasto-language.pdf">Slideshow (PDF)</a></strong> ·
  <a href="https://blasto.dev/blog/">Blog</a> ·
  <a href="https://blasto.dev/updates/">Daily updates</a>
</p>

<p align="center">
  <strong>📊 <a href="docs/presentations/blasto-language.pdf">Blasto Language 0.8.0 · Technical Deep Dive slideshow (PDF, 21 slides)</a></strong>
</p>

**Blasto is an open-source language for building fast apps.** Our goal is to help you spot missing business rules, turn decisions into tests and catch mistakes when you or an AI change the code.

### Three tickets. Four seats.

Three guests buy tickets for a bus tour. Their guide rides free. The booking app counts paid tickets, so it reserves three seats. **The guide has nowhere to sit.**

Here’s how we want the three tools to work together.

1. **Blasto AI** asks, “Does the guide ride on the same bus?” You decide the rule. Everyone who rides needs a seat.
2. **Blasto Spec** keeps [examples of that rule](spec/website/tour.blastospec) with the project. Three guests and one guide need four seats. Four guests need six seats if both guides ride.
3. **Blasto** runs the [seat calculation](spec/website/tour.blasto). If a rewrite drops the guide, the test shows the missing seat before anyone books the trip.

**[Try all three groups](https://blasto.dev/blasto/#projects)** or [test the rule locally](spec/README.md#check-tour-seats-with-the-cart-and-greeting). The group without a guide passes even with the bug. That’s why the business detail matters.

**What about the ride back?** One of two guides rides to the museum with four guests. That’s five seats. If both guides ride back, they need six. In the [offline exercise](ai/README.md#the-ride-back), the assistant asks only about the ride you still need to plan. If both counts are open, [choose which ride to discuss first](ai/README.md#choose-which-ride-to-discuss-first). It uses handwritten suggestions. No model runs.

You can also [try a saved AI fix on a copy](docs/CHANGE_REVIEW.md) and check the three original groups on native and WebAssembly builds.

**Editor preview.** [Set up VS Code or Cursor](editors/vscode/README.md) to see errors as you type and look up a function without leaving your file. Build the CLI from this source tree first.

[Blasto Vibe](https://blasto.dev/vibe/) is a private workspace available by invitation. Bring your own AI and keep your editor. [See how Vibe brings these tools together](GOALS.md#blasto-vibe).

**[Our Website Started in a Facebook Group.](https://blasto.dev/blog/the-last-table/)** Follow a Wagyu steakhouse from its first website to two mobile apps in our Blasto Vibe story. [See what you can test today](docs/showcases/steakhouse.md).

**Blasto OS (coming soon)**

[Blasto OS](https://blasto.dev/os/) is a lightweight Linux desktop and command-line system in development. It uses Debian 13 (Trixie), the LXQt desktop and Btrfs snapshots for rollback. The team writes new system tools in Blasto. No release date is set. [Follow development on GitHub](https://github.com/blastoinc/os).

<p align="center">
  <a href="https://blasto.dev/blasto.mp4">
    <picture>
      <source media="(prefers-reduced-motion: reduce)" srcset="https://blasto.dev/blasto-film.jpg">
      <img src="docs/blasto-demo.webp" width="100%" alt="Blasto AI asks what you mean. Blasto Spec turns answers into tests. Build a fast app in Blasto, test it as it changes and decide what ships.">
    </picture>
  </a>
</p>

<p align="center">
  <strong><a href="https://blasto.dev/blasto.mp4">▶ Watch with sound · 32 seconds</a></strong> ·
  <a href="GOALS.md#the-film-in-words">Read the film</a> ·
  <a href="https://blasto.dev/blasto/#walkthrough">See a repair step by step</a>
</p>

**Available today** · [Blasto 0.8.0](#get-blasto) · [Run your first file](#run-a-single-file) · [Language guide](docs/language/) · [Six small models tested](benchmarks/open-model/typescript/)

Write TypeScript-style code. Blasto checks it and compiles it through safe Rust to native code or WebAssembly. Your app can run offline without a model. When a test fails, [ask AI for a fix](docs/language/fix.md). Blasto tests the change on a copy. **You decide what ships.**

**In development** · Spec and the assistant are [optional source previews](docs/handoffs/README.md). [Try a saved suggestion offline](ai/README.md), [draft a rule](ai/README.md#draft-a-specification-from-decisions), or [compare two versions](ai/README.md#explain-what-the-app-did). The preview uses sample data and makes no model calls.

**We use it here.** Read [the first spec for blasto.dev](spec/website/). It covers tour seats, cart totals and the requests our greeting service should accept. [Explore the website](https://blasto.dev/) or [see how the three projects fit together](GOALS.md#how-the-three-projects-fit-together).

**Source preview.** A program can [import a reusable `.blasto` package](docs/language/packages.md) with `pkg:owner/repo@v1`. The compiler saves the exact commit in `blasto.lock`. `blasto:stripe` still means the compiler module.

**Source preview after 0.5.0.** [Blasto Spec](spec/) is built into the native command. From a source checkout, run `cargo build --release --locked` and then `target/release/blasto spec check spec/website/cart.blastospec` to validate the four cart examples. Add `--also spec/website/greeting.blastospec` to [check both files together](spec/README.md#check-both-website-rules-together). The checker lists all eight examples as skipped until you supply reports from your app. It works offline with any language. To explain an app to someone new, [`blasto spec describe`](spec/README.md#describe-an-app-in-plain-words) now gives an offline overview in the source build. Add `--ai` to send the specs to an AI. To ask one question, such as how many seats are left, [`blasto spec ask`](spec/README.md#ask-a-question-about-the-specs) reads the same files on your computer and never calls a model.

**Breaking change.** Blasto 0.8.0 accepts only TypeScript-style `.blasto` files. Check `blasto --version` before running these examples. If you have 0.4.0, keep your existing compiler for older projects until you rewrite them.

## Try a starter

[Install Blasto](#get-blasto) with Homebrew, npm or Cargo, or [run it in Docker](#run-with-docker). See the Windows row below for WinGet availability and the MSI.

**Source preview.** From this checkout, run `cargo build --release --locked` and put `target/release` first on your PATH. Start a cafe API with two passing tests.

```sh
blasto new my-app --template api
blasto test my-app/src/main.blasto
```

Choose `api`, `worker`, `cli`, `cgi`, `chat` or `cron` with [the starter guide](docs/language/cli.md#choose-a-starter). Run `node playground/server.mjs` to edit trusted examples in the [local playground](playground/). Explore the [chat and weather apps](examples/apps/) or preview the [VS Code and Cursor extension](https://github.com/blastoinc/blasto/tree/aab354f2fda338c2728532254f57e60df188cd83/editors/vscode/) in PR #335.

## Get Blasto

Choose one path for your computer. All examples use [Blasto 0.8.0](https://github.com/blastoinc/blasto/releases/tag/v0.8.0). Working on an older project? Use the [0.4.0 examples](https://github.com/blastoinc/blasto/tree/v0.4.0/examples) with that compiler.

| Your computer | Start here |
| --- | --- |
| Mac with Apple silicon | [Homebrew](#install-with-npm-or-homebrew) |
| Windows x64 | [Signed MSI](https://github.com/blastoinc/blasto/releases/download/v0.8.0/Blasto-0.8.0-x64.msi) |
| Linux x64 | [Linux archive](https://github.com/blastoinc/blasto/releases/download/v0.8.0/blasto-0.8.0-linux-x64.tar.gz) |

Check the [build tools](#choose-your-development-tools) for your computer. After installation, open a terminal and run:

```sh
blasto doctor
blasto new hello
cd hello
blasto run
```

Expect `Hello, Blasto!`. Use a new name if the directory already exists. The default starter needs no project settings.

<details>
<summary>Other installation methods and downloads</summary>

- [Mac Apple silicon archive](https://github.com/blastoinc/blasto/releases/download/v0.8.0/blasto-0.8.0-darwin-arm64.tar.gz) and [Windows compiler ZIP](https://github.com/blastoinc/blasto/releases/download/v0.8.0/blasto-0.8.0-win32-x64.zip).
- [Checksums](https://github.com/blastoinc/blasto/releases/download/v0.8.0/SHA256SUMS). Verify direct downloads before installing.
- [Cargo](#install-with-cargo), [npm](#install-with-npm-or-homebrew), [Docker](#run-with-docker), or [build from source](#install-from-source).
- WinGet: use the MSI for now. The catalog does not list Blasto yet. Check with `winget show --id BlastoInc.Blasto --exact --source winget` before trying `winget install`.

</details>


## Run a single file

Three tickets at $5 each cost $15. Save this as `main.blasto`.

```blasto
function total(price: u32, quantity: u32): u32 {
    return price * quantity;
}

function main(price: u32, quantity: u32): void {
    console.log(total(price, quantity));
}
```

Run this command from the folder where you saved the file. The two numbers after `--` become the arguments to `main`.

```sh
blasto run main.blasto -- 5 3
```

```output
15
```

`u32` means a whole number from 0 through 4,294,967,295. Blasto checks the inputs and stops if the total is too large. Try changing `3` to `4` to see the total change to `20`.

## Install with Cargo

Install [Rust 1.88 or newer](https://rustup.rs/) and your [system build tools](#choose-your-development-tools). Keep them installed so Blasto can compile your programs.

```sh
cargo install blasto --version '=0.8.0' --locked
blasto doctor
```

`doctor` checks that Blasto can build a program. To create a project, run these commands in a directory where `hello` doesn’t exist.

```sh
blasto new hello
cd hello
blasto run
```

Blasto runs `src/main.blasto` and prints `Hello, Blasto!`.

## Install with npm or Homebrew

**[npm](https://www.npmjs.com/package/blasto)** requires Node.js 22 or newer plus the same Rust and system tools as Cargo. The package supports Linux x64 with glibc, Apple Silicon Macs and Windows x64.

```sh
npm install --global blasto@0.8.0
blasto doctor
```

**[Homebrew](packaging/homebrew/)** installs Rust for you on macOS or Linux. Add the project’s package repository once.

```sh
brew tap blastoinc/tap https://github.com/blastoinc/blasto.git
brew install blastoinc/tap/blasto
blasto doctor
```

## Run with Docker

The [Docker image](https://hub.docker.com/r/blastoinc/blasto) includes the compiler and build tools for Linux amd64 and arm64.

```sh
docker run --rm --network none blastoinc/blasto:0.8.0 doctor
```

Run the [ticket example](#run-a-single-file) from the folder containing `main.blasto`. The container can read your source folder but cannot write to it.

```sh
docker run --rm --network none -v "$PWD:/work:ro" blastoinc/blasto:0.8.0 run main.blasto -- 5 3
```

## Choose where to run your app

[Compare hosting options](docs/self-hosting.md) for Cloudflare Workers, your own server or your computer. The guide covers existing examples and planned adapters.

## Build a program with lists and functions

With the current source build, [search files and convert a spreadsheet](examples/apps/devtools-cli/) or [watch your computer and save quick notes](examples/apps/desktop-app/). Both apps run locally.
With the latest source build, [chat across two tabs](examples/apps/realtime-chat/) or [check the weather](examples/apps/weather-app/) in a terminal or browser. Both apps run on your computer. The weather app includes an offline sample.

The remaining examples use files from the repository. With 0.8.0 installed, substitute `blasto` for `target/release/blasto` except where an example calls for a newer source build.

[Count the guests](examples/guests.blasto) from a line of text or [add up prices](examples/prices.blasto) with one reusable function. These commands print `3` and `9`.

```sh
printf '%s\n' 'Sam, Lee, Jo' | target/release/blasto examples/guests.blasto
target/release/blasto examples/prices.blasto
```

[Add up expenses from a file](examples/expenses.blasto) with one whole-dollar amount on each line. [Read a number from text](docs/language/syntax.md#read-a-number-from-text) to catch a typo before printing the total.

[Print seat numbers](examples/seat-numbers.blasto) with `for (let seat = 1; seat <= 3; seat++)`. The [last seat](docs/language/syntax.md#include-the-last-number) is 3.

Look up a function with `target/release/blasto doc --builtins`. Use `--json` for coding agents. [Library catalog](docs/language/cli.md#look-up-library-functions) · [Syntax guide](docs/language/syntax.md) · [What stays stable](verification/syntax/)

## Add up a lunch order

The [lunch example](examples/order.blasto) adds a $4 sandwich, a $3 drink and a $2 cookie. It prints `9`. Build from [source](#install-from-source) and make sure `target/release/blasto --help` lists `explore`.

```sh
target/release/blasto examples/order.blasto
target/release/blasto test examples/order.blasto --doc --coverage
```

The first command uses a [list and a loop](docs/language/syntax.md#add-up-a-list-of-prices). The second checks the example written above the function. You can also [see which web routes and tests use a function](docs/language/documentation.md) or [check what changed](docs/CHANGE_REVIEW.md).

**What if two fixes pass the same tests?** Blasto can [find an example where they disagree](docs/EXPLORE.md#compare-two-answers). You choose the right answer and [save it as a test](docs/EXPLORE.md#keep-the-example-as-a-test) so the bug is easier to catch next time. These checks work without AI.

Want to see which menu items cost $5 or less? In the latest source, run `target/release/blasto examples/affordable.blasto`. The [menu example](examples/affordable.blasto) uses `for (const price of prices)` and an `if` block to count two items. You can also [count down with `while`](docs/language/syntax.md#repeat-while-a-condition-is-true).

**Source preview after 0.5.0.** [Pick a snack](examples/pick-snack.blasto) with `menu.find(item => item.price <= budget)`. Run `target/release/blasto examples/pick-snack.blasto` with a [fresh source build](#install-from-source). You’ll see `Apple` for $3 and `No match` for $1. [See how to handle a missing match](docs/language/syntax.md#find-a-snack-within-budget).

In the latest checkout, run `target/release/blasto examples/groceries.blasto`. The [shopping list](docs/language/syntax.md#grow-a-shopping-list) starts empty. Add milk twice, check off the second carton and remove the first. The remaining carton is checked, so Blasto prints `true`. Try to [remove an item that’s already gone](docs/language/syntax.md#keep-the-list-after-a-failed-edit). Or [add bread to a saved list](examples/reload.blasto) with `JSON.parse`. The [pantry guide](docs/language/cli.md#read-a-grocery-list-from-a-file) uses a real file and shows how to [find a bad item](docs/language/cli.md#find-the-bad-item).

See how Blasto [tells an empty list from a damaged one](examples/first-item.blasto). If the list is too big, [ask for a shorter one](docs/language/syntax.md#check-the-list-size). Or [serve a two-item menu](docs/language/web.md#find-a-menu-item) that gives a friendly reply when someone asks for the third item.

[Build a shopping list](examples/shopping/) that works offline. Add tea, check off the milk, close the page and reopen it. Blasto makes each item in your browser. JavaScript saves the list on your device.

The [lunch menu](examples/products.blasto) keeps each item’s name and price together in an object with a typed interface. Run `target/release/blasto examples/products.blasto` in the latest checkout. Tea costs $4 and soup costs $5, so the total is `9`. You can also [pass the whole product to a function](examples/tea.blasto) that reads its price.

**Source preview after 0.5.0.** [Read one ticket from JSON](docs/language/syntax.md#read-one-ticket-from-json) with a [fresh source build](#install-from-source). Run `target/release/blasto examples/read-ticket.blasto`. A ticket with a seat prints `Seat 7`. A missing seat prints `Check your ticket.`.

**Source preview.** A café can list today's [Gmail](docs/language/gmail.md) messages and send a reply. The same inbox jobs work with Outlook and Fastmail. IMAP reads a mailbox on your own server, and SMTP delivers the message.

**Source preview after 0.5.0.** [Clean up a guest list](examples/guest-names.blasto) with `guests.map(cleanName).filter(hasName)`. Run `target/release/blasto examples/guest-names.blasto` to see `Jo, Lee`. [Test each helper on its own](docs/language/syntax.md#reuse-a-helper-on-a-list).

**Source preview after 0.6.0.** [Count votes, use fractions and handle every kind of order](docs/language/types.md) with maps, floats and enums. If you forget one kind of order, Blasto names it before the program runs. [Keep an order with its customer and items](docs/language/types.md#put-records-and-lists-inside-each-other), and [read CSV, YAML and TOML files](docs/language/core-modules.md#spreadsheets). Use a [fresh source build](#install-from-source).

## Keep two totals separate

In Blasto 0.8.0, [two books](examples/totals.blasto) cost $10 in the cart and $12 with delivery. `cart.total(2)` and `invoice.total(2)` make it clear which price you want. Run `target/release/blasto examples/totals.blasto` to see both answers. [How namespaces work](docs/language/syntax.md#group-helpers-with-namespaces).

## Build a page with Blasto

The Blasto Inc marketing website [blasto.dev](https://blasto.dev/) is built and deployed separately from this language repository.

To make your own page, try a [shop heading](docs/language/syntax.md#build-a-web-page) or [a list of shops](examples/shops.blasto). Write `<h1>{{ shop }}</h1>` in `html.template`. Blasto checks the name and escapes the text so **Tea & Cake** displays as written.

Use [HTML templates](docs/language/syntax.md#html-templates) anywhere in a `.blasto` program. The [ticket desk page](examples/browser/page.blasto) uses one template for both section headings and chooses the price address at build time.

### Call Blasto from JavaScript

Five guests need **Two rows**. In the [ticket desk example](examples/browser/), change the guest count and the answer updates immediately, even offline after the page loads. Only the price button asks the server for an answer.

```js
import { Blasto } from "./seat-kit/blasto.mjs";

const shop = await Blasto.load();
const rows = shop.seating(5); // "Two rows"
```

[Build the two files](docs/language/cli.md#call-blasto-from-javascript) with `--emit=browser --function seating`. JavaScript loads `program.wasm` once and calls the Blasto function on your device.

**Source preview.** [Check in a pottery class](examples/check-in/) with one public calculation for the browser and the Worker. The page shows three seats left after two arrivals. Build from this checkout for `export function`. You can also [look up the latest price](examples/catalog/) with `findLast`. A free item shows zero. An item without a price shows `missing`.

To share a calculation between files, [try the market example](examples/market/). In a source build, `target/release/blasto run examples/market/main.blasto -- 3` prints `375` cents for three bags of apples.

### Put the ticket desk on your own site

**Source preview.** [Make pickup labels for cafe orders](examples/apps/cloudflare-worker-api/) with a Cloudflare Worker or [collect messages in a guestbook](examples/apps/cgi-guestbook/) with a CGI form. Both examples include local tests.

On a shared host that allows native CGI, [build a small upload folder](examples/browser/cgi/) with the page and a compiled price program. The host starts the program when a customer asks for a price. On your own server, [use Apache or Nginx](examples/browser/proxy/) to send price requests to a running Blasto program. Both use the same [price code](examples/browser/server/quote.blasto).

## Build and inspect

Use the same `main.blasto` with the source build. Check for errors, build an optimized executable, or inspect the generated assembly.

```sh
target/release/blasto check main.blasto
target/release/blasto build main.blasto --release
target/release/blasto build main.blasto --release --emit=asm -o main.s
```

The Blasto compiler generates Rust and uses the Rust toolchain to build your program. Blasto prints the executable’s location. You can run that file on a compatible computer without installing Blasto or Rust. See the [command guide](docs/language/cli.md) for WebAssembly builds and other options. On x86-64 Linux, [turn the cart’s assembly back into a running program](docs/language/cli.md#run-the-cart-from-assembly) with the latest source checkout.

## Install from source

Install the [development tools](#choose-your-development-tools) including a C compiler. Cargo downloads the locked dependencies for Tree-sitter and its PHP grammar on the first build. Installed programs run without Tree-sitter or PHP. Download or clone [the repository](https://github.com/blastoinc/blasto), then run these commands from its top directory. This keeps your installed version separate.

```sh
cargo build --release --locked
target/release/blasto --version
```

The version should read `blasto 0.8.0`. Run `target/release/blasto --help` to list the commands. On Windows use `target/release/blasto.exe`.

### Choose your development tools

Install [Rust 1.88 or newer with Cargo](https://rustup.rs/). Building native programs also requires the C build tools on Linux, Xcode Command Line Tools on macOS, or MSVC C++ build tools and the Windows SDK on Windows. The optional [Linux x64 offline kit](docs/language/sdk.md) bundles the tools for the preview.

## What this preview supports

The [guest list example](examples/gate.blasto) takes a name, the number of free seats and the size of a group. Its `main` function declares a type for each input. The `--` separates Blasto’s options from your program’s inputs.

```sh
target/release/blasto run examples/gate.blasto -- Alex 4 3
```

This prints `Alex`. Change the group size from `3` to `5` and it prints `Waitlist`. The group gets in only if everyone fits. A comparison such as `group <= seats` returns a `boolean`, either `true` or `false`.

You can also [translate a small PHP function](docs/language/migration.md) that works with whole numbers. This command reads the PHP file without running it or asking AI.

```sh
target/release/blasto import php examples/migration/add.php
```

The command prints editable Blasto code. The [comparison](examples/migration/) checks that PHP, native Blasto and WebAssembly agree on 606 prices. Importing a whole PHP application is outside this preview.

The [development importer](docs/language/migration.md#choose-a-function-in-the-development-checkout) can also translate related functions together. Run `target/release/blasto import php examples/migration/tickets.php --list` to see which ones it recognizes. Use `--function admission` in place of `--list` to translate the ticket rule and its seat counter. Blasto leaves the PHP file unchanged.

## From a crash to a draft PR

Imagine your app crashes when staff arrive before the first guest. With the source build, you can [connect your model and GitHub](docs/language/connect.md). If a test repeats a simple math crash, Blasto can try a fix, check it against your extra tests and open a draft for you to review.

Use `--pr` to confirm before sharing a fix. Choose `--auto-pr OWNER/REPO` to allow one attempt for that version of your code. Both modes leave your local file alone. The model request comes before the GitHub confirmation. You control merging and deployment.

You can also [reproduce the missing seat from a browser test](examples/browser-repair/) or [set up repairs in GitHub Actions](docs/GITHUB_ACTIONS.md#open-a-draft-pr-for-a-real-regression). For a running app, [collect small alerts](examples/alerts/) on a separate machine. You can [read filtered cloud logs](examples/alerts/CLOUD.md) and [preview one queued crash](examples/alerts/QUEUE.md) without starting AI.

## Find a missing test

The [ticket example](examples/tickets.blasto) checks two groups. Both include staff. What happens when two guests arrive without any staff?

Use the source build for both commands. The second command needs Node.js 22+.

```sh
target/release/blasto test examples/tickets.blasto --coverage
target/release/blasto suggest-tests examples/tickets.blasto --function seats --json
```

The first command shows that the tests called `seats`. They still missed the group without staff. The second prints a request you can use to [try new inputs](docs/language/fix.md#find-a-missing-test). Both commands work offline. Add `--model` with a model name to ask AI for ideas. You choose the expected answer and add the test yourself.

## Test and replay a saved repair

**Local experiment.** [Try a fix on a local web server](docs/language/web.md#try-a-fix-on-your-computer). Count seats for three guests and one staff member. Approve the change in your terminal, try it on one request in twenty, then keep it for this session or roll it back. This experiment never deploys a service.

Three items at $5 each should cost $15. The [cart example](examples/cart.blasto) adds `5 + 3` and returns $8. A test catches the mistake.

[GitHub Actions](docs/GITHUB_ACTIONS.md#from-ci-to-a-reviewed-fix) tests five examples on every pull request. An eligible failure on `main` links to the owner’s repair workflow. When the owner requests a fix for a real failure, [Auto PR](docs/GITHUB_ACTIONS.md#open-a-draft-pr-for-a-real-regression) proposes the verified change as a draft by default. The demo never opens a PR. Tests alone need no model or API key. The [setup script](.github/Blasto-Models.py) suggests model IDs and saves the owner’s chosen API keys in GitHub environment secrets.

To try a correction **offline**, install Node.js 22 or newer and add Rust’s WebAssembly target once. Then use the saved reply. No model is needed.

```sh
rustup target add wasm32-wasip1
target/release/blasto fix examples/cart.blasto --reply examples/repair/cart-reply.json
```

To ask a **local model**, use the same tools and start [Ollama](https://ollama.com/) with `qwen2.5-coder:7b` already installed.

```sh
target/release/blasto fix examples/cart.blasto --model qwen2.5-coder:7b
```

To use **OpenAI, Anthropic or Google Gemini** without a local server, follow the [hosted model guide](docs/language/fix.md#use-a-hosted-model). Choose `--remote` or use a [saved hosted model](docs/language/connect.md) with `--configured`. Both need the provider’s API key. Selected code and examples leave your machine. API charges may apply. Add `--hidden-tests examples/repair/cart.tests` to keep a fourth example out of the request.

Blasto runs the tests first. It checks the proposed change by running all three tests again, once as a native program and once in WebAssembly using WASI. The saved reply changes `price + quantity` to `price * quantity`. A live model may suggest something different.

[Review the proposal](docs/language/fix.md). Blasto leaves the source untouched unless you add `--apply`, which saves a backup and writes the verified change. Use trusted programs and review the tests too. A passing test only covers the cases you wrote. In the latest source, [see how an extra test catches a shortcut](docs/language/repair.md#catch-a-shortcut).

You can also [reproduce the bug in Docker](docs/language/sdk.md#reproduce-the-bug-before-asking-for-a-fix) and check a saved suggestion in a fresh container. The Linux x64 SDK checks the resource limits before sending the file. This mode cannot save an edit or call a model. In the latest source, [ask a local model between those checks](docs/language/repair.md#ask-for-a-suggestion-between-two-checks) with `blasto propose`. Read the failing test first. You choose when to send it.

Use [`blasto generate`](docs/language/generation.md) to request a missing expression. See the [test guide](docs/language/repair.md) for more checks.

## Run a native web server

```sh
target/release/blasto serve examples/web.blasto
```

The first build may download additional Rust packages. Open [http://127.0.0.1:3000/](http://127.0.0.1:3000/) to see `{"message":"Hello, Blasto!"}`. Stop the server with Ctrl+C. See the [web guide](docs/language/web.md) and [Docker example](examples/docker/) for packaging. The [Worker guide](docs/language/worker.md) shows the same greeting in Cloudflare’s local development server.

Use `@GET` for public calculations. Anyone who can reach the server can call the route. Blasto checks the numbers you send but has no sign-in or permission checks. Keep private data out of requests and replies. [See the web safety plan](PLAN.md#web-safety-checks).

**Source preview after 0.5.0.** To let several visitors’ calculations run at once, try `target/release/blasto serve examples/web.blasto --threads 4`. The [local server](docs/language/web.md#run-requests-in-parallel) uses one thread by default. To split work on a list inside a native command-line program, use [`parallelMap`](GOALS.md#pick-how-the-work-runs).

## Run the same cart in three places

[One PHP function](examples/migration/cart.php) multiplies the item price by the quantity. Its [Blasto translation](examples/migration/cart.blasto) runs from a terminal, in a local server and in a Worker. Three $5 items should cost $15.

```sh
target/release/blasto run examples/migration/cart.blasto -- 5 3
target/release/blasto build examples/migration/cart.blasto --emit=worker --release -o target/cart-worker
```

The first command prints `15`. The second needs `rustup target add wasm32-wasip1` and creates a new Worker folder. Follow the [local setup](docs/language/worker.md#use-a-shopping-cart-instead) or try `cart.blasto` in the [browser](https://blasto.dev/blasto/#examples). The [offline repair check](examples/migration/#repair-an-imported-cart) compares the corrected total with PHP across five carts. [Try the fix in Chromium](docs/language/migration.md#check-the-repaired-cart-in-a-browser) or [edit a local cart](docs/language/migration.md#keep-the-cart-open-while-you-edit) that keeps working when a change fails its tests.

## Generate docs from code

Write a `///` comment above a function. Blasto shows the comment alongside the function’s inputs and return type. Try the [ticket example](examples/tickets.blasto).

```sh
target/release/blasto doc examples/tickets.blasto
```

Add `--json` for tools that read [generated documentation](docs/language/documentation.md).

## Learn Blasto

**Looking for one function?** With Blasto 0.8.0, run `target/release/blasto map examples/shopping --find grocery --json`. The [local project map](docs/language/documentation.md#find-a-function-in-a-project) tells your coding assistant where the function lives and which tests use it. No AI call is required. Agents without a terminal can read a saved [blasto-map.json](examples/shopping/blasto-map.json). Create one with `blasto map --save` in the project folder using that same source build.

[See how the assistant flags a missing rule for a full class](ai/README.md#ask-a-question-without-sharing-the-app). This source exercise checks a live lookup and a saved map. Both produce the same short prompt. It uses handwritten replies and runs no model.

**Working with a small model?** Use `target/release/blasto doc --agent=examples` for [four examples](src/agent/cards.txt) or `target/release/blasto doc --agent` for the [short guide](src/agent/short.txt). Use `doc --builtins --json` for exact calls. The [reading guide](src/agent/reading.txt) shows how to follow a program by hand. These guides work offline.

[Practice reading and writing Blasto](benchmarks/open-model/training-v2/), from a crate label to a cabin booking report. Keep new questions aside to see what a model learned.

[Compare six local models with TypeScript](benchmarks/open-model/typescript/) or [run a benchmark in GitHub Actions](benchmarks/open-model/compact/ACTIONS.md). We count a program that compiles separately from one that gives the right answers. We only check TypeScript statically. Hosted requests require the owner’s approval and can cost money.

[Try a project with 12 files](benchmarks/open-model/project-tasks/). Can an assistant find the file that handles a train transfer, predict what it prints and correct the walking time? Compare its work with and without a project map.

``console.log(`Stop ${7}`);`` writes `Stop 7` on one line. [Try printing a label and a number](docs/language/syntax.md#print-a-label-and-a-number).

Start with the [quick start](docs/language/), [syntax guide](docs/language/syntax.md) and [command guide](docs/language/cli.md). With a source build, run `blasto doc --cli --json` to list every command with flags and examples, and `blasto doc --stdlib --json` to list library modules. The [standard library](docs/language/stdlib.md) can read a database, send a message, keep a file online or look up a user. Coding assistants can use the [chapter index](https://blasto.dev/llms.txt) or the [language guide](https://blasto.dev/blasto/guide.md).

**Can your AI find the right file and explain what it prints?** [Try these GitHub Actions recipes](benchmarks/open-model/RECIPES.md) or [check several lines of output](benchmarks/open-model/lines/).

Want to make a game? Try the [Blasto Bug Rush prompt for Roblox Studio](examples/roblox/). Catch a runaway beetle, fix the roller coaster and ride it with friends. The [seat puzzle](examples/roblox/seats.blasto) runs in Blasto. The game uses Roblox’s Luau.

## Website

[Run Blasto on Cloudflare](https://blasto.dev/cloudflare/) and see which data center answers. The server chooses a greeting using the current hour. Expand the example to see the Blasto code.

[blasto.dev](https://blasto.dev/) runs three prebuilt examples in a separate browser worker and shows the generated Rust. The demos receive only your example inputs and return plain text. Each run has a two-second limit. See [where Blasto runs](docs/CLOUDFLARE.md).

## Installers and testing

Run `cargo test --locked` from the repository root to test the compiler. The [build workflow](.github/workflows/build.yml) also checks installations and examples. To try a sandbox account, follow the [sandbox guide](docs/live-sandbox-testing.md). See [package details](packaging/REGISTRY-COPY.md), [Windows installation](packaging/windows/) and [release instructions](packaging/release/). Maintainers [sign the Mac, Linux and Windows packages](docs/CODE_SIGNING.md) for a release build. Pull request and CI builds stay unsigned. A version tag fails if signing cannot run.

[Project goals](GOALS.md) · [Brainstorm and research](BRAINSTORM.md) · [Engineering plan](PLAN.md) · [Development review](REVIEW.md)

**[How Blasto started](GOALS.md#how-blasto-started)** · Over dinner, my friend Charlie suggested I build a programming language. Later, Slack conversations with [Serhii Antifieiev](https://github.com/serhii-antifieiev) got me asking a bigger question. How do we know AI built what we meant? · Chris Muench

## License

Blasto uses the [MIT License](LICENSE).
