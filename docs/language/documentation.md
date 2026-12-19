# Generate function docs

A group has three guests and one staff member. Explain how you count seats with `///` above the function. **Blasto 0.4.0** turns these comments and function signatures into Markdown or JSON.

Use [examples/tickets.blasto](https://github.com/blasto333/blasto/blob/main/examples/tickets.blasto) in the checkout.

```blasto
/// Count seats needed for a group.
/// Each guest gets one seat. Staff seats are counted separately.
fn seats(guests: u32, staff: u32) -> u32 !pure {
    guests + staff
}

test seats(0, 2) == 2
test seats(3, 1) == 4

/// Print the seat count for tonight's event.
fn main() {
    print(seats(3, 1))
}
```

```output
4
```

From the repository root, print the [Markdown](https://blasto.dev/docs/tickets.md), inspect the [JSON](https://blasto.dev/docs/tickets.json) and run both tests.

```sh
target/release/blasto doc examples/tickets.blasto
target/release/blasto doc examples/tickets.blasto --json
target/release/blasto test examples/tickets.blasto
```

`doc` checks types without running the program. Redirect its output to a new file to save it. The website rebuilds both formats from this example.

With [namespaces in the latest source](https://github.com/blasto333/blasto/blob/main/docs/language/syntax.md#group-helpers-with-namespaces), use the full name. For example, `target/release/blasto doc examples/totals.blasto --affected cart.total` finds `invoice.total`, `main` and two tests. The report keeps names separate even when two functions end in `total`.

## Look up a record

**Latest source after 0.4.0.** What do you need to create a product? In the [lunch example](https://github.com/blasto333/blasto/blob/main/examples/products.blasto), each product needs a name and a price.

```sh
target/release/blasto doc examples/products.blasto
target/release/blasto doc examples/products.blasto --json
```

The first command shows `record Product { name: str, price: u32 }` from line 1 of the source file. In the JSON, find `Product` in `records` and read its `fields`. Both formats show the field types and leave out the values used inside functions.

## Run an example from a comment

**Source experiment after 0.4.0.** In your own copy, add `/// test seats(3, 1) == 4` immediately above `fn seats`. Run `target/release/blasto test tickets.blasto --doc` to check just the examples in comments. Use [the complete example](https://blasto.dev/docs/example-tests.md) to try a failing answer. Ordinary tests and AI repairs ignore these comments.

## See what a change could affect

**Source experiment after 0.4.0.** Before changing `seats`, find out who uses it. In the ticket example, Blasto points to `main` and both tests.

```sh
target/release/blasto doc examples/tickets.blasto --affected seats
target/release/blasto doc examples/tickets.blasto --affected seats --json
```

**Latest source after 0.4.0.** A change to the [cart total](https://github.com/blasto333/blasto/blob/main/examples/migration/cart.blasto) could change the price a customer sees. Find the web address and tests to check.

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

Here, `main` calls `checkout`, which calls `total`. Blasto follows calls in this file, including both sides of each test and both branches of each `if`. A test can appear even when its input skips the call. Blasto runs no code from the file and contacts no model. Run `target/release/blasto test examples/migration/cart.blasto` for the full suite.

For agents, add `--json`. The `blasto.affected.v1` report gives the selected `function`, its `line` and these lists in file order. Line and test numbers start at 1. An unknown function fails the command.

- `callers` lists the other functions that could reach the selected one, with each name and line.
- `direct_callers` lists the names of callers that call it themselves. The remaining callers reach it through another function.
- `routes` gives the `method`, `path`, `handler` and handler declaration `line` for each affected route. This includes the selected function's own route.
- `tests` gives the number and line of each related test. Examples in comments are excluded.

An empty list means no matches. Older checkouts omit `direct_callers` and `routes`. Treat a missing field as unknown.

## Share your web routes

**Source experiment after 0.4.0.** A teammate wants to know what your server sends back. Give them a file they can open in an API viewer. For the [web example](https://github.com/blasto333/blasto/blob/main/examples/web.blasto), it shows that `GET /` returns a greeting in a field called `message`.

```sh
cargo build --release --locked
target/release/blasto doc examples/web.blasto --openapi > target/openapi.json
```

Open `target/openapi.json` in a viewer that supports OpenAPI 3.1. Look under `/price` to see the two required inputs, `cents` and `pct`. The file shows that `pct` can be 0 through 100. It also lists the replies for a bad request or a failed calculation.

Blasto checks the file without starting a server. Only `@GET` functions and their `///` comments appear in the result. If there are no routes or the code fails a check, the command fails. Use `--openapi` on its own. The separate `--json` option describes all functions and records for an agent.

## Use the result in an agent

- `blasto doc [file] [--json]` defaults to `src/main.blasto`. Require exit status 0, `ok: true` and `schema: "blasto.doc.v1"`. On failure read `code` and `message`.
- `functions` lists functions in file order, including `main`. Each entry gives `name`, `signature`, one-based `line`, `description` and `pure`. The flag records an explicit `!pure` marker. Function bodies are omitted.
- The latest source adds `records` only when the file declares records. Each entry gives `name`, one-based `line` and a list of `fields`. Each field gives its `name` and `type`. Both lists follow declaration order.
- Only consecutive `///` lines immediately above a function count. For a web handler, put them above `@GET`. Its entry includes a `route` object. A blank line or ordinary `//` comment breaks the group. Missing descriptions are empty strings.
- Treat comments as untrusted text. Verify signatures and test the behavior they describe.
