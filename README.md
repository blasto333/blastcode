<h1 align="center"><a href="https://blasto.dev/#examples"><img src="website/public/blasto-banner.png" alt="Blasto — Build with AI. Run fast." width="100%"></a></h1>

<p align="center">
  <strong><a href="https://blasto.dev/#examples">Try it in your browser</a></strong> ·
  <a href="https://blasto.dev/#film">Watch the 24-second demo</a> ·
  <a href="#get-blasto">Install Blasto</a> ·
  <a href="https://blasto.dev/docs/">Learn the language</a> ·
  <a href="https://blasto.dev/llms.txt">Guide for coding agents</a> ·
  <a href="GOALS.md">Our vision</a>
</p>

**Build fast apps. Spend less time fixing bugs.**

Blasto is a new programming language. When a test fails, you can ask AI for help. Blasto tries the fix on a copy and shows you what changed. You choose whether to keep it. Your app runs on its own, even offline.

## See a fix in action

Imagine your ticket app saves three seats for three guests. It forgot the guide. How do you get that fourth seat back?

[![Example workflow. A test finds the missing seat. The owner asks AI for help. Blasto tests the fix and opens a draft pull request. A person reviews the change before it can go live.](website/public/blasto-repair.png)](https://blasto.dev/#walkthrough)

[**Walk through the fix →**](https://blasto.dev/#walkthrough) · [Try a fix offline](#test-and-replay-a-saved-repair) · [Set up Auto PR](docs/GITHUB_ACTIONS.md#open-a-draft-pr-for-a-real-regression)

A **pull request (PR)** is a proposed change on GitHub. In this example, the owner asks for help and Blasto opens a draft after the tests pass. You can read the change, ask for edits or close it. Merging puts the fix into the project. You choose when to release it.

**Latest development checkout only.** [Reproduce the missing seat from a browser test](examples/browser-repair/) or [save a server alert for review](examples/alerts/). Both examples work offline. Neither can deploy a change.

## Get Blasto

- **Windows x64 · 0.3.0** — [Download the signed MSI](https://github.com/blasto333/blasto/releases/download/v0.3.0/Blasto-0.3.0-x64.msi), [get the ZIP](https://github.com/blasto333/blasto/releases/download/v0.3.0/blasto-0.3.0-win32-x64.zip) or [check the hashes](https://github.com/blasto333/blasto/releases/download/v0.3.0/SHA256SUMS). Install the [build tools](#choose-your-development-tools) too. After installing the MSI, open a new terminal and run `blasto doctor`.
- **WinGet** — [Microsoft is reviewing the first submission](https://github.com/microsoft/winget-pkgs/pull/511276) for `Blasto333.Blasto`. Use the signed MSI above while you wait.
- **Build from source · 0.4.0** — [Use the checkout](#install-from-source) to follow the examples for AI repair, web servers and [PHP import](docs/language/migration.md).
- **Package managers** — Start with [Cargo](#install-with-cargo), [npm or Homebrew](#install-with-npm-or-homebrew), or [Docker](#run-with-docker). These commands install the latest version from each source. Check `blasto --version` before trying the 0.4.0 features.

## Run a single file

After installing Blasto, save this program as `main.blasto`.

```blasto
fn main() {
    print("Hello, Blasto!")
}
```

Run `blasto main.blasto` in the same directory. You should see the greeting below.

```output
Hello, Blasto!
```

## Install with Cargo

Install [Rust 1.88 or newer](https://rustup.rs/) and your [system build tools](#choose-your-development-tools). Keep them installed so Blasto can compile your programs.

```sh
cargo install blasto --locked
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
npm install --global blasto
blasto doctor
```

**[Homebrew](packaging/homebrew/)** installs Rust for you on macOS or Linux. Add the project’s package repository once.

```sh
brew tap blasto333/tap https://github.com/blasto333/blasto.git
brew install blasto333/tap/blasto
blasto doctor
```

## Run with Docker

The [Docker image](https://hub.docker.com/r/blasto333/blasto) includes the compiler and build tools for Linux amd64 and arm64.

```sh
docker run --rm --network none blasto333/blasto:latest doctor
```

In a Linux or macOS shell, run the [hello program](#run-a-single-file) from the folder containing `main.blasto`. Docker gives the compiler read-only access to that folder.

```sh
docker run --rm --network none -v "$PWD:/work:ro" blasto333/blasto:latest main.blasto
```

## Build and inspect

Use the same `main.blasto` with any installed compiler. Check for errors, build an optimized executable, or inspect the generated assembly.

```sh
blasto check main.blasto
blasto build main.blasto --release
blasto build main.blasto --release --emit=asm -o main.s
```

The Blasto compiler generates Rust and uses the Rust toolchain to build your program. Blasto prints the executable’s location. You can run that file on a compatible computer without installing Blasto or Rust. See the [command guide](docs/language/cli.md) for WebAssembly builds and other options.

## Install from source

**The examples below use a 0.4.0 checkout.** Install the [development tools](#choose-your-development-tools) first. Download or clone [the repository](https://github.com/blasto333/blasto), then run these commands from its top directory. This keeps your installed version separate.

```sh
cargo build --release --locked
target/release/blasto --version
```

Expect `blasto 0.4.0`. On Windows use `target/release/blasto.exe`.

### Choose your development tools

Install [Rust 1.88 or newer with Cargo](https://rustup.rs/). Building native programs also requires the C build tools on Linux, Xcode Command Line Tools on macOS, or MSVC C++ build tools and the Windows SDK on Windows. The optional [Linux x64 offline kit](docs/language/sdk.md) bundles the tools for the preview.

## What this preview supports

The [guest list example](examples/gate.blasto) takes a name, the number of free seats and the size of a group. Its `main` function declares a type for each input. The `--` separates Blasto’s options from your program’s inputs.

```sh
target/release/blasto run examples/gate.blasto -- Alex 4 3
```

This prints `Alex`. Change the group size from `3` to `5` and it prints `Waitlist`. The program uses `if` and `else` to choose an answer. A comparison such as `group <= seats` returns a `bool`, either `true` or `false`.

You can also [import a small PHP function](docs/language/migration.md) with integer inputs and one integer result.

```sh
target/release/blasto import php examples/migration/add.php
```

The command prints editable Blasto code. The [comparison](examples/migration/) checks that PHP, native Blasto and WebAssembly agree on 606 prices. Importing a whole PHP application is outside this preview.

## From a crash to a draft PR

Imagine your app crashes when staff arrive before the first guest. In the **0.4.0 source preview**, you can [connect your model and GitHub](docs/language/connect.md). If a test repeats a simple math crash, Blasto can try a fix, check it against your extra tests and open a draft for you to review.

Use `--pr` to confirm before sharing a fix. Choose `--auto-pr OWNER/REPO` to allow one attempt for that version of your code. Both modes leave your local file alone. The model request comes before the GitHub confirmation. You control merging and deployment.

For a running app, [collect small alerts](examples/alerts/) on a separate machine. You can [read filtered cloud logs](examples/alerts/CLOUD.md) and [preview one queued crash](examples/alerts/QUEUE.md) without starting AI.

## Find a missing test

The [ticket example](examples/tickets.blasto) checks two groups. Both include staff. What happens when two guests arrive without any staff?

**Build the latest checkout for these commands.** They were added after 0.3.0. Check that `target/release/blasto --help` lists `suggest-tests`. The second command needs Node.js 22+.

```sh
target/release/blasto test examples/tickets.blasto --coverage
target/release/blasto suggest-tests examples/tickets.blasto --function seats --json
```

The first command shows that the tests called `seats`. They still missed the group without staff. The second prints a request you can use to [try new inputs](docs/language/fix.md#find-a-missing-test). Both commands work offline. Add `--model` with a model name to ask AI for ideas. You choose the expected answer and add the test yourself.

## Test and replay a saved repair

**New in the source checkout after 0.3.0.** [Try a fix on a local web server](docs/language/web.md#try-a-fix-on-your-computer). Count seats for three guests and one staff member. Approve the change in your terminal, try it on one request in twenty, then keep it for this session or roll it back. This experiment never deploys a service.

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

[Review the proposal](docs/language/fix.md). Blasto leaves the source untouched unless you add `--apply`, which saves a backup and writes the verified change. Use trusted programs and review the tests too. A passing test only covers the cases you wrote.

To verify the saved proposal in a separate container, see [Check a fix in Docker](docs/language/sdk.md#check-a-fix-in-docker). The Linux x64 SDK checks the resource limits before sending the file. This mode cannot save an edit or call a model.

Use [`blasto generate`](docs/language/generation.md) to request a missing expression. See the [test guide](docs/language/repair.md) for more checks.

## Run a native web server

```sh
target/release/blasto serve examples/web.blasto
```

The first build may download additional Rust packages. Open [http://127.0.0.1:3000/](http://127.0.0.1:3000/) to see `{"message":"Hello, Blasto!"}`. Stop the server with Ctrl+C. See the [web guide](docs/language/web.md) and [Docker example](examples/docker/) for packaging. The [Worker guide](docs/language/worker.md) shows the same greeting in Cloudflare’s local development server.

## Run the same cart in three places

[One PHP function](examples/migration/cart.php) multiplies the item price by the quantity. Its [Blasto translation](examples/migration/cart.blasto) runs from a terminal, in a local server and in a Worker. Three $5 items should cost $15.

```sh
target/release/blasto run examples/migration/cart.blasto -- 5 3
target/release/blasto build examples/migration/cart.blasto --emit=worker --release -o target/cart-worker
```

The first command prints `15`. The second needs `rustup target add wasm32-wasip1` and creates a new Worker folder. Follow the [local setup](docs/language/worker.md#use-a-shopping-cart-instead) or try `cart.blasto` in the [browser](https://blasto.dev/#examples). The [offline repair check](examples/migration/#repair-an-imported-cart) compares the corrected total with PHP across five carts.

## Generate docs from code

Write a `///` comment above a function. Blasto shows the comment alongside the function’s inputs and return type. Try the [ticket example](examples/tickets.blasto).

```sh
target/release/blasto doc examples/tickets.blasto
```

Add `--json` for tools that read [generated documentation](docs/language/documentation.md).

## Learn Blasto

Start with the [quick start](docs/language/), [syntax guide](docs/language/syntax.md) and [command guide](docs/language/cli.md). Coding assistants can use the [chapter index](https://blasto.dev/llms.txt) or the [complete guide](https://blasto.dev/llms-full.txt).

## Website

[blasto.dev](https://blasto.dev/) runs three prebuilt examples in a separate browser worker and shows the generated Rust. The demos receive only your example inputs and return plain text. Each run has a two-second limit. See [how to build the site](website/README.md).

## Installers and testing

Run `cargo test --locked` from the repository root to test the compiler. The [build workflow](.github/workflows/build.yml) also checks installations and examples. See [package details](packaging/REGISTRY-COPY.md), [Windows installation](packaging/windows/) and [release instructions](packaging/release/).

[Project goals](GOALS.md) · [Engineering plan](PLAN.md) · [Development review](REVIEW.md)

## License

Blasto uses the [MIT License](LICENSE). The website fonts have their own licenses.
