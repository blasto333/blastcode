# Quick start

You have six seats and four guests. Save this program as `main.blasto` to see how many seats are free.

```blasto
fn main() {
    let seats = 6;
    let guests = 4;
    print(seats - guests)
}
```

```output
2
```

## Try the website examples

[Run a cart](https://blasto.dev/#examples) and change the quantity. Inputs stay in your browser. The page can run only the three prebuilt examples. You can download the programs and their source. Keep credentials and private data out of them.

Each example runs in a separate Web Worker. Blasto gives the example its inputs and a way to print text. The WebAssembly program gets no access to the page, network, cookies or files. The browser stops the worker if it takes longer than two seconds. These limits apply to the website demos. Your own WebAssembly host controls the permissions it grants.

For a server example, [run the live greeting](https://blasto.dev/cloudflare/). A Cloudflare Worker runs the Blasto function on each request. The browser uses JavaScript to display the answer.

**Latest source after 0.4.0 only.** Want your own web page to show **Two rows** for five guests? The [browser example](https://github.com/blasto333/blasto/tree/main/examples/browser) lets JavaScript call `shop.seating(5)` on the visitor’s device. Follow **Call Blasto from JavaScript** in the [compiler guide](https://blasto.dev/docs/cli.md) to build the two files with `--emit=browser`.

On shared hosting, the latest source also supports [CGI](https://github.com/blasto333/blasto/tree/main/examples/browser/cgi) with `--emit=cgi`. If your hosting plan allows native CGI programs, the web server can run the ticket price calculation for each request without giving you administrator access.

## Run your first file

Install [Rust](https://rustup.rs/) 1.88+ and a native linker. With Node.js 22+ on a [supported host](https://github.com/blasto333/blasto#install-with-npm-or-homebrew), run `npm install --global blasto@0.4.0`. Keep Rust installed. The [Linux x64 offline SDK](https://blasto.dev/docs/sdk.md) bundles the tools and uses `./bin/blasto`.

On Windows x64, [download the signed Blasto 0.4.0 installer](https://github.com/blasto333/blasto/releases/download/v0.4.0/Blasto-0.4.0-x64.msi) while [Microsoft reviews the first WinGet submission](https://github.com/microsoft/winget-pkgs/pull/511276). To build programs, install Rust, the MSVC C++ build tools and the Windows SDK.

**After Blasto appears in the WinGet catalog**, you can install it from PowerShell instead.

```powershell
winget install --id Blasto333.Blasto --exact --source winget
```

Open a new terminal in the folder containing `main.blasto` and run these commands.

```sh
blasto --version
blasto doctor
blasto check main.blasto --json
blasto run main.blasto
```

`doctor` checks your tools. A successful `check` prints `{"ok":true}`. The last command prints `2`. Change `guests` to `5` and run it again. You should see `1`.

## Where can I run it?

You just ran a command-line program. You can also [package a program in Docker](https://github.com/blasto333/blasto/tree/main/examples/docker) or [start a web server](https://blasto.dev/docs/#start-the-server). The [project goals](https://github.com/blasto333/blasto/blob/main/GOALS.md#one-codebase-optimized-for-each-target) cover phone apps and embedded devices, which are still planned.

## Get the preview

Blasto 0.2.0 supports `blasto run main.blasto`. Version 0.2.1 adds the shortcut `blasto main.blasto`.

**Blasto 0.3.0** adds typed inputs, `bool`, `if` and `else`. Get the examples from the [repository](https://github.com/blasto333/blasto). If Blasto 0.4.0 is installed, skip the build step and use `blasto` in place of `target/release/blasto`. These commands leave the installed compiler in place.

```sh
cargo build --release --locked
target/release/blasto run examples/gate.blasto -- Alex 4 3
```

Four seats fit three guests, so the program prints `Alex`. On Windows use `target/release/blasto.exe`.

Read the [syntax](https://blasto.dev/docs/syntax.md) and [compiler commands](https://blasto.dev/docs/cli.md). Preview guides cover [function docs](https://blasto.dev/docs/documentation.md), [local HTTP routes](https://blasto.dev/docs/web.md), [PHP import](https://blasto.dev/docs/migration.md), [tests and replay](https://blasto.dev/docs/repair.md), [local fixes](https://blasto.dev/docs/fix.md), [code generation](https://blasto.dev/docs/generation.md) and [a local Worker](https://blasto.dev/docs/worker.md).

## Make a short list in HTML

**Latest source after 0.4.0 only.** A single line of HTML can repeat for each shop in a list. Try [shops.blasto](https://github.com/blasto333/blasto/blob/main/examples/shops.blasto) from the repository root. The first build needs a C compiler and downloads the project’s dependencies.

```sh
cargo build --release --locked
target/release/blasto check examples/shops.blasto
target/release/blasto run examples/shops.blasto
```

Use `html.template` for text in HTML in any `.blasto` file. The development compiler needs no template import or extra flag. Look for two list items. The first says `Tea &amp; Cake` in the HTML so the browser shows **Tea & Cake**. Add a third shop to `shops` and run the file again. See **HTML templates** in the [syntax guide](https://blasto.dev/docs/syntax.md).

## Count a guest list

**Latest source after 0.4.0.** A guest list arrives as one line of text. [Split the names](https://blasto.dev/docs/#split-text-into-a-list) and [pass the list to a function](https://blasto.dev/docs/#pass-a-list-to-a-function). This [program](https://github.com/blasto333/blasto/blob/main/examples/guests.blasto) skips blank names and prints `3`.

```sh
printf '%s\n' 'Sam, Lee, Jo' | target/release/blasto examples/guests.blasto
```

Run `target/release/blasto doc --builtins` for [examples of each library function](https://blasto.dev/docs/#look-up-library-functions). See the [compact grammar](https://blasto.dev/docs/#compact-grammar) to check a spelling.

## Group related functions

**Latest source after 0.4.0 only.** Run `target/release/blasto examples/totals.blasto`. It shows the price before and after delivery. [Namespaces](https://github.com/blasto333/blasto/blob/main/docs/language/syntax.md#group-helpers-with-namespaces) let both functions use the name `total` in a single file.

## Give an item a name and price

With the latest source after 0.4.0, [two menu items](https://github.com/blasto333/blasto/blob/main/examples/products.blasto) form a list of records. Run `target/release/blasto examples/products.blasto` for the total or `target/release/blasto doc examples/products.blasto` to see the fields.

## Check off the milk

**Latest source after 0.4.0 only.** Run `target/release/blasto examples/groceries.blasto`. [Handle a damaged list](https://github.com/blasto333/blasto/blob/main/examples/first-item.blasto) with `if let`. The same check lets a [menu](https://github.com/blasto333/blasto/blob/main/examples/menu.blasto) handle a missing item. [Reopen a saved list](https://github.com/blasto333/blasto/blob/main/examples/reload.blasto) with `json.decode`, [read a file](https://blasto.dev/docs/cli.md) with `@stdin` or start an empty [shopping list](https://github.com/blasto333/blasto/blob/main/examples/groceries.blasto). Add two cartons of milk, check off the second and remove the first. The program prints `true` because the remaining carton is checked off.

In the same checkout, run `target/release/blasto examples/remove-item.blasto`. [Try to remove a second item](https://blasto.dev/docs/#keep-the-list-after-a-failed-edit) when there is only one. The program explains why it couldn’t do that and shows the unchanged list.

## Turn a test into a game

[Blasto Bug Rush](https://github.com/blasto333/blasto/tree/main/examples/roblox) is a prompt for Roblox Studio. Fix a roller coaster by choosing how to count its seats. The example includes two tests you can run in Blasto. Roblox uses Luau to run the ride.

## Before generating code

For a small local model, try [the short writing guide](https://blasto.dev/llms-short.txt) and [the offline command](https://blasto.dev/docs/#give-a-small-model-a-writing-guide). For text or reading tasks, [pick a focused guide](https://blasto.dev/docs/#pick-a-guide-for-a-specific-task). Always run tests on trusted code to check the result.

- Check `blasto --version`. Version 0.3.0 or later supports `test`, `doc`, `@GET`, `serve`, `import php`, `generate`, `replay` and `fix`.
- Blasto 0.4.0 adds [model setup and draft PRs](https://blasto.dev/docs/connect.md), [helper coverage](https://blasto.dev/docs/cli.md) and [test suggestions](https://blasto.dev/docs/fix.md). Check `target/release/blasto --help` for `suggest-tests`. Treat a suggested input as a question. Determine the answer from the requirements.
- Write one UTF-8 `.blasto` file with one `main`. Use `print` in `main`. Give helpers typed inputs and a result type. Leave the last expression without a semicolon.
- The latest source checkout after 0.4.0 adds [fixed and growable lists, range loops and combined conditions](https://blasto.dev/docs/syntax.md). Run `target/release/blasto check examples/affordable.blasto` to check for direct list loops and `if` blocks. That checkout also has `while`, `break` and `continue`. Check `target/release/blasto --help` for `test --doc` before trying [examples in comments](https://blasto.dev/docs/example-tests.md). Installed 0.4.0 and earlier versions lack these experiments.
- Check the development CLI for `import php` with `--list` before using [Tree-sitter imports](https://blasto.dev/docs/migration.md) or [JSON, text and HTML](https://blasto.dev/docs/syntax.md). The first source build needs a C compiler and downloads locked dependencies.
- Use integers, strings and booleans. Module imports, outbound HTTP and user-defined async functions remain unavailable.
- Prefer saved replies for offline verification. Use `--remote` or a hosted `--configured` choice only with permission to share the selected code and incur API charges. Keep extra examples local with `--hidden-tests`.
- Run `blasto check main.blasto --json`, fix the first error and check again. The latest source after 0.4.0 can [suggest an edit](https://blasto.dev/docs/#preview-a-compiler-suggestion) without calling AI. Add `--save-as fixed.blasto` to `check --json --suggest` to [save a checked copy](https://blasto.dev/docs/#save-a-suggested-fix). Run trusted code and compare its output with the expected result. The [complete guide](https://blasto.dev/llms-full.txt) is available in one request.
