# Review a proposed change

Three guests buy tickets. Their guide rides free. The booking app counts paid tickets and leaves the guide without a seat. A saved AI suggestion counts all four riders. Before you accept it, check that it changed only the calculation. Did the tests or the web address change too?

Use `blasto diff before.blasto after.blasto` to compare two files. It reads and type-checks both files without running either program, calling a model or changing your source.

## Try it on a copy

Use Rust 1.88+ and Cargo from the [project checkout](https://github.com/blastoinc/blasto). The saved fix also needs Node.js 22+ and the Rust `wasm32-wasip1` target. These commands use a temporary folder in Bash.

```sh
cargo build --release --locked
folder=$(mktemp -d)
before=examples/repair/seats.blasto
after="$folder/after.blasto"
cp "$before" "$after"
target/release/blasto fix "$after" --reply examples/repair/seats-reply.json \
  --hidden-tests examples/repair/seats.tests --apply
target/release/blasto diff "$before" "$after" --only-body seats
```

The two tests in the program cover three guests with one guide and two guests traveling alone. The separate file checks four guests with two guides. They need six seats. Blasto checks all three groups on native and WebAssembly builds before it saves the fix to your copy. The comparison counts only the two tests inside the file.

```text
Source changed. API unchanged.
Tests unchanged (2 before, 2 after).
Only the final expression of seats changed.
```

Try changing `"/seats"` to `"/guestlist"` in the copy. Run the last command again. It reports both the added and removed GET paths and fails the check because the web address changed.

## Review a record

Save a copy of [products.blasto](https://github.com/blastoinc/blasto/blob/main/examples/products.blasto) as `copy.blasto` in the project root. In the copy, change `interface Product { name: string; price: u32; }` to `interface Product { price: u32; name: string; }`. Compare the two files.

```sh
target/release/blasto diff examples/products.blasto copy.blasto
```

You should see `Record Product changed`. Blasto checks the field names, types and order. Moving the whole declaration to another line leaves the record unchanged.

## Check an AI suggestion

The ordinary comparison succeeds when both files can be checked, even if the changes are extensive. Use `--only-body seats` when an agent may change exactly one calculation. Both files must have the same value-returning helper. As with AI repairs, `--only-body` rejects files containing loops, mutable locals or records. The final expression must differ and the new expression must meet the [repair rules](language/fix.md). Every byte outside that expression must match, including comments, spaces, line endings, earlier declarations, other functions and tests. A missing helper or an unchanged file fails this check.

For automation, add `--json`. Require exit status zero, `ok: true`, schema `blasto.diff.v1` and the intended `only_body` name. The report includes the following fields.

- `source_changed` compares the complete files.
- `api_changed` covers record changes, added or removed functions, parameter names and types, return types and GET contracts. Blasto compares every declared function, including `main`. In the source preview, adding or removing `export` counts as a signature or record change. An exported function has `"exported": true` in its description.
- When either file declares records, `records` lists changes in name order. Each entry gives only the record `name` and its `kind` of change (`added`, `removed` or `changed`). An empty list means the records match.
- `get_added` and `get_removed` list paths. The per-function `before` and `after` entries show changed response fields and effective query limits even when the path stays the same.
- `tests_changed` compares the ordered test expressions and expected answers. Moving a test down by a line alone has no effect. `tests_before` and `tests_after` count cases.
- `doc_tests_changed` compares attached `/// test` examples and their function names separately. `doc_tests_before` and `doc_tests_after` count these lines. Blasto reads the examples as text here. Use [`test --doc`](https://blasto.dev/docs/example-tests.md) to check their answers.
- `functions` lists changes by name. `body_changed` compares everything inside the braces, including comments and spacing. The report omits body text and test values.

A scope violation returns a nonzero status with `ok: false`, `code: "scope"` and the comparison. Invalid arguments or files return diagnostics. Treat either as a failed check.

A matching interface can still produce a wrong answer. Review the source and run the tests. This command checks GET declarations in one file. It cannot detect outbound network activity, changes to hosting permissions or effects in other files. Sensitive changes still require human approval.
