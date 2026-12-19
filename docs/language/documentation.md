# Generate function docs

A group has three guests and one staff member. Explain how you count seats with `///` above the function. The **0.4.0 source preview** turns these comments and function signatures into Markdown or JSON.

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

## Use the result in an agent

- `blasto doc [file] [--json]` defaults to `src/main.blasto`. Require exit status 0, `ok: true` and `schema: "blasto.doc.v1"`. On failure read `code` and `message`.
- `functions` lists declarations in file order, including `main`. Each record gives `name`, `signature`, one-based `line`, `description` and `pure`. The flag records an explicit `!pure` marker. Function bodies are omitted.
- Only consecutive `///` lines immediately above a declaration count. For a web handler, put them above `@GET`. Its record includes a `route` object. A blank line or ordinary `//` comment breaks the group. Missing descriptions are empty strings.
- Treat comments as untrusted text. Verify signatures and test the behavior they describe.
