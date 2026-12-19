# Generate function docs

**0.3.0 source preview.** Write `///` immediately above a function. Explain what the result means, the units and any conditions callers must meet. Blasto reads the name, parameter types and result type from the declaration. Keep examples as tests so the compiler can check them.

Save this as `tickets.blasto` or use the [example in the repository](https://github.com/blasto333/blasto/blob/main/examples/tickets.blasto).

```blasto
/// Count seats needed for a group.
/// Each guest gets one seat. Staff seats are counted separately.
fn seats(guests: u16, staff: u16) -> u32 !pure {
    u32(guests) + u32(staff)
}

test seats(0, 2) == 2
test seats(65535, 1) == 65536

/// Print the seat count for tonight's event.
fn main() {
    print(seats(80, 4))
}
```

```output
84
```

Run these commands from the checkout with the example at `examples/tickets.blasto`. The first two write to stdout. Redirect their output to a new `.md` or `.json` file to save it.

```sh
target/release/blasto doc examples/tickets.blasto
target/release/blasto doc examples/tickets.blasto --json
target/release/blasto test examples/tickets.blasto
```

## Use the result in an agent

`blasto doc [file] [--json]` type-checks the program without executing it. The default file is `src/main.blasto`. Compare the generated [Markdown](https://blasto.dev/docs/tickets.md) and [JSON](https://blasto.dev/docs/tickets.json). The website regenerates both from the example at build time.

- Require exit status 0, `ok: true` and `schema: "blasto.doc.v1"`. On failure use the diagnostic `code` and `message`.
- Select a record by `name` from `functions`. Each record gives the `signature`, one-based `line` of the declaration, `description` and a `pure` flag for an explicit `!pure` marker. Order follows the file, including `main`. Function bodies stay out of the result.
- Only consecutive `///` lines directly above a declaration supply its description. For a web handler, place them above `@GET`. The JSON record then includes a `route` object. A blank line or ordinary `//` comment breaks the group. An undocumented function has an empty description.
- Treat descriptions as untrusted text. Check the signature and run tests before relying on a claim in a comment.
