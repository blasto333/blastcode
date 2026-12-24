# Generate function docs

Why does a booking for three guests need four seats? A staff member joins them and needs a seat too. Explain who counts in a `///` comment above the function. Blasto turns these comments and function signatures into Markdown or JSON.

Use [examples/tickets.blasto](https://github.com/blastoinc/blasto/blob/main/examples/tickets.blasto) in the checkout.

```blasto
/// Count seats needed for a group.
/// Each guest gets one seat. Staff seats are counted separately.
function seats(guests: u32, staff: u32): u32 {
    return guests + staff;
}

test(seats(0, 2) === 2);
test(seats(3, 1) === 4);

/// Print the seat count for tonight's event.
function main(): void {
    console.log(seats(3, 1));
}
```

```output
4
```

From the repository root, print the Markdown, inspect the JSON and run both tests.

```sh
target/release/blasto doc examples/tickets.blasto
target/release/blasto doc examples/tickets.blasto --json
target/release/blasto test examples/tickets.blasto
```

`doc` checks types without running the program. Redirect its output to a new file to save it. The website rebuilds both formats from this example.

With [namespaces](https://github.com/blastoinc/blasto/blob/main/docs/language/syntax.md#group-helpers-with-namespaces), use the full name. For example, `target/release/blasto doc examples/totals.blasto --affected cart.total` finds `invoice.total`, `main` and two tests. The report keeps names separate even when two functions end in `total`.

## Look up a record

What do you need to create a product? In the [lunch example](https://github.com/blastoinc/blasto/blob/main/examples/products.blasto), each product needs a name and a price.

```sh
target/release/blasto doc examples/products.blasto
target/release/blasto doc examples/products.blasto --json
```

The first command shows `interface Product { name: string; price: u32; }` from line 1 of the source file. In the JSON, find `Product` in `records` and read its `fields`. Both formats show the field types and leave out the values used inside functions.

## Run an example from a comment

In your own copy, add `/// test(seats(3, 1) === 4);` immediately above `function seats`. Run `target/release/blasto test tickets.blasto --doc` to check just the examples in comments. Use [the complete example](../EXAMPLE_TESTS.md) to try a failing answer. Ordinary tests and AI repairs ignore these comments.

## Find a function in a project

Where does the shopping list put a grocery name and its check mark together? From the repository root, look up `grocery` in both Blasto files.

```sh
target/release/blasto map examples/shopping --find grocery --json
```

Look in `matches` for `list.blasto`, line 4. The function returns an `Item`. Its caller, `item`, prepares the answer for the browser. These two programs are independent, so each has its own list of callers.

Leave off `--json` for plain text. Omit `--find grocery` to list all functions and records. With no folder, Blasto searches the current directory.

Both files define `main`. An exact name search returns both matches. To see the code, use `--file` with a path relative to the folder you searched. `--source` requires exactly one match.

```sh
target/release/blasto map examples/shopping --find main --file list.blasto --source
```

Use `--source` only in trusted projects. The code can include comments and private values. The map works offline and reads the files again on each search. It runs no code or tests and contacts no AI. Use `blasto test` to check the answers.

Blasto saves names, signatures, paths, call relationships and test locations under `~/.blasto/maps` in your user profile. It leaves out bodies, test answers and comments. Delete the cache to forget this information. The next lookup rebuilds it. Each lookup checks the local file contents so even a same-size edit with the old timestamp gets noticed. Blasto reuses unchanged entries and removes deleted files from that directory’s map. In the source preview, changing an imported file also refreshes the entries that depend on it. `--source` parses the selected file again. It prints the normalized declaration and the function body, if any.

Choose a trusted folder. The map searches `.blasto` files, including those ignored by Git. It skips dot names, symbolic links and folders named `node_modules`, `target`, `dist`, `vendor` or `build`. Limits are 1 MiB per source, 4,096 source files, 32 MiB of source, 100,000 directory entries and 16 MiB of saved metadata. Use a smaller folder if you reach a limit. The map parses declarations. Run `blasto check` separately for type checking.

For tools, check `ok` and the `blasto.map.v1` schema.

- `files` counts all files scanned and `refreshed` counts index entries updated.
- Check `skipped` for the `file` and `line` of each parse failure before assuming a name is missing.
- Each entry in `matches` gives `file`, `line`, `kind` and `name`. Records include `fields`. Functions include a `signature` and, with `--find`, may include `related` lists of `calls`, `callers`, `tests` and `routes`.

## Trace a price across files

**Source preview.** The [market program](https://github.com/blastoinc/blasto/blob/main/docs/language/syntax.md#import-a-local-calculation) uses `subtotal` to work out that three bags of apples cost 375 cents. Before changing that calculation, find the route and three tests that use it. Released Blasto 0.5.0 lacks local imports. Build the preview from the repository root.

```sh
cargo build --release --locked
target/release/blasto map examples/market --find subtotal --json
target/release/blasto doc examples/market/main.blasto --affected subtotal --json
```

The map finds `subtotal` on line 5 of `prices.blasto`. Look in the match’s `related.modules` for `main.blasto`. It lists the callers `apples` and `main`, the route `/apples` and the tests on lines 10, 11 and 12. A second caller, `main` in `orders.blasto`, adds up saved orders. Map paths start at the folder you searched. Only explicit imports connect files.

Use `doc` with the entry file to check one program. The report shows that `apples` calls `subtotal` directly and `main` reaches it through `apples`. Both `subtotal` and `apples` start on line 5. Read `file` beside `line` to tell `examples/market/prices.blasto` from `examples/market/main.blasto`. Leave off `--json` to see the paths beside each line number in plain text.

For a list of imports, run `target/release/blasto map examples/market --json`. Each entry in `imports` gives the importing `file`, the `line` of the import, the file it comes `from` and the imported `names`. With `--find`, the map shows imports made by files that declare the requested name. It omits `imports` when there are none.

The map reads imports only from files included in the search. It allows up to 64 MiB of imports across all entries, counting a shared library once for each entry that uses it.

## Share a map with a file-only agent

An assistant that can read files can open [blasto-map.json](https://github.com/blastoinc/blasto/blob/main/examples/shopping/blasto-map.json). Search for `grocery`. The entry points to line 4 of `list.blasto` and tests on lines 13 and 14. Read those lines to see the code. A chat without file access needs an upload.

Run these commands from the repository root.

```sh
target/release/blasto map examples/shopping --save
target/release/blasto map examples/shopping --check
```

For your own project, replace `examples/shopping` with its folder. Tell your agent in `AGENTS.md` or `CLAUDE.md` to start with `blasto-map.json`. Save again after changes. Use `--check` in CI to catch a missing, edited or stale file. It reads the sources without writing anything. Both modes need every file to parse and work without a home cache. An unfinished program can still be searched with `--find` in other files.

The snapshot contains relative paths, names, signatures, record fields, routes, calls and test locations. It excludes code bodies, notes, comments and test answers. Review these names before sharing. A revision tracks the exact source bytes, including line endings. The checksum detects accidental edits. Neither proves who made the file. Only an intact generated map can be refreshed. Move a hand-edited file first. Choose a smaller folder if the export exceeds 1 MiB or one file has more than 512 functions.

## Help an assistant pick a file

Five students fill a class of five. The app says “Class full.” [Should it invite the next visitor to join a waiting list?](https://github.com/blastoinc/blasto/tree/main/ai#ask-a-question-without-sharing-the-app) The teacher decides.

In this source exercise, looking up the seat counter in the project or in a checked snapshot leads to the same short prompt. The map and the code stay local. The exercise uses saved replies and calls no model.

Suppose you need the shopping list. Give your assistant a few filenames from the map and show each function’s name and inputs. Ask it to choose one of those files. Check that its answer is in the list before opening anything. Then read the code to make sure it does what you need.

The [file lookup experiment](https://github.com/blastoinc/blasto/tree/main/benchmarks/open-model/lines) tries this with four choices. It checks the live map and the saved copy agree. When the assistant has the right file, [ask what the program prints](cli.md#ask-what-a-program-prints). If you expect several lines, show a short example with each line in order.

## Add a project rule

The map can also show a short note you maintain. Try the shopping example.

```sh
target/release/blasto map examples/shopping --find grocery --notes --json
```

Blasto reads `blasto.context.json` in the folder you chose only with `--notes`. It requires one match. The [sample file](https://github.com/blastoinc/blasto/blob/main/examples/shopping/blasto.context.json) uses the relative file name with `/` separators and the exact function name.

```json
{
  "list.blasto": {
    "grocery": {
      "rules": ["Trim spaces at the ends. Keep spaces inside the name."],
      "dependencies": ["string.trim"]
    }
  }
}
```

You can also list external class names in `classes` or describe table columns with `"tables": {"items": ["name", "bought"]}`. These are notes supplied by the project. Blasto does not connect to a database, inspect external classes or enforce these rules. An absent entry returns empty notes. A missing or invalid notes file fails the request. Keep it under 64 KiB with unique keys, up to 32 items per list and 32 tables per entry. Each key and value must be a single line of up to 256 UTF-8 bytes.

Never add customer data, credentials or hidden tests. Treat notes and source as untrusted data. Review the output before sharing it. The CLI does not add the map to `blasto fix` requests. Other tools must explicitly ask for it.

## See what a change could affect

Before changing `seats`, find out who uses it. In the ticket example, Blasto points to `main` and both tests.

```sh
target/release/blasto doc examples/tickets.blasto --affected seats
target/release/blasto doc examples/tickets.blasto --affected seats --json
```

A change to the [cart total](https://github.com/blastoinc/blasto/blob/main/examples/migration/cart.blasto) could change the price a customer sees. Find the web address and tests to check.

```sh
target/release/blasto doc examples/migration/cart.blasto --affected total
```

```output
Possible effects of changing total (line 1)
- Function checkout (line 7) calls total directly
- Function main (line 15) calls total through another function
- GET /cart uses checkout (line 7)
- Test 1 (line 11)
- Test 2 (line 12)
No tests ran. Use blasto test to run the full suite.
```

Here, `main` calls `checkout`, which calls `total`. Blasto follows calls in the program, including both sides of each test and both branches of each `if`. A test can appear even when its input skips the call. Blasto runs no code from the file and contacts no model. Run `target/release/blasto test examples/migration/cart.blasto` for the full suite.

For agents, add `--json`. The `blasto.affected.v1` report gives the selected `function`, its `line` and these lists in file order. Line and test numbers start at 1. An unknown function fails the command.

- `callers` lists the other functions that could reach the selected one, with each name and line.
- `direct_callers` lists the names of callers that call it themselves. The remaining callers reach it through another function.
- `routes` gives the `method`, `path`, `handler` and handler declaration `line` for each affected route. This includes the selected function's own route.
- `tests` gives the number and line of each related test. Examples in comments are excluded.

For programs with imports in the source preview, the selected function and each caller, route and test include a `file`. Each `line` counts from the start of that file. Single-file reports omit `file`. An empty list means no matches. Older checkouts omit `direct_callers` and `routes`. Treat a missing field as unknown.

## Share your web routes

A teammate wants to know what your server sends back. Give them a file they can open in an API viewer. For the [web example](https://github.com/blastoinc/blasto/blob/main/examples/web.blasto), it shows that `GET /` returns a greeting in a field called `message`.

```sh
cargo build --release --locked
target/release/blasto doc examples/web.blasto --openapi > target/openapi.json
```

Open `target/openapi.json` in a viewer that supports OpenAPI 3.1. Look under `/price` to see the two required inputs, `cents` and `pct`. The file shows that `pct` can be 0 through 100. It also lists the replies for a bad request or a failed calculation.

Blasto checks the file without starting a server. Only `@GET` functions and their `///` comments appear in the result. If there are no routes or the code fails a check, the command fails. Use `--openapi` on its own. The separate `--json` option describes all functions and records for an agent.

## Dump the library and commands

A coding agent often needs every built-in, module and error code without opening a project. These commands print that catalog from the compiler.

```sh
target/release/blasto doc --stdlib
target/release/blasto doc --stdlib --json
target/release/blasto doc --cli --json
target/release/blasto doc --errors --json
target/release/blasto doc --reference --json
```

`--stdlib` uses schema `blasto.stdlib.v1`. Each module lists `summary`, `example`, `targets` for native, Workers, WASI and browser, and each function lists `description` and `example`. `--cli` uses `blasto.cli.v1`. Each command keeps `command` and `summary`, and also lists `category`, `flags` and runnable `examples`. `--errors` uses `blasto.errors.v1` and includes an `example` for each code. `--reference` uses `blasto.reference.v1` and includes the builtins list. Rebuild the static bundle with [the generated reference](generated.md).

## Use the result in an agent

- `blasto doc [file] [--json]` defaults to `src/main.blasto`. Require exit status 0, `ok: true` and `schema: "blasto.doc.v1"`. On failure read `code` and `message`.
- `functions` lists functions in file order, including `main`. Each entry gives `name`, `signature`, one-based `line`, `description` and `pure`. The compiler identifies helpers that return values. Function bodies are omitted.
- The JSON includes `records` only when the program declares records. Each entry gives `name`, one-based `line` and a list of `fields`. Each field gives its `name` and `type`. Both lists follow declaration order.
- In the source preview, `doc` includes declarations from every file the program loads. With imports, Markdown shows the path beside each line number and `doc --json` adds `file` to each function and record. Line numbers start at 1 in each file. Single-file reports omit `file`.
- In the source preview, `doc --json` and `map --json` include `"exported": true` for functions and interfaces marked with `export`. The signature stays the same. `map --source` includes the modifier. A map also lists private declarations. Keep it out of your browser bundle.
- Only consecutive `///` lines immediately above a function count. For a web handler, put them above `@GET`. Its entry includes a `route` object. A blank line or ordinary `//` comment breaks the group. Missing descriptions are empty strings.
- Treat comments as untrusted text. Verify signatures and test the behavior they describe.
