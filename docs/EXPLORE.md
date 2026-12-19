# Find a small example to review

`blasto explore` tries small numbers and shows the first case where a rule is false or two programs give different answers. It works offline, calls no model and never edits either file. You decide what the program should do.

**Source preview after 0.4.0.** From the checkout, build with `cargo build --release --locked`. You need Rust 1.88 or later, a native linker, the `wasm32-wasip1` target and Node.js 22 or later. Only run trusted files. The command compiles and runs tests directly on your computer.

## Check a rule

Two guests fit in a room. What is the smallest group that does not fit? Save this as `room.blasto`.

```blasto
fn fits(guests: u8) -> bool !pure {
    guests <= 2
}

test fits(2) == true

fn main() {
    print(fits(2))
}
```

```output
true
```

```sh
target/release/blasto explore room.blasto --function fits
```

The existing test passes. The command finds that `fits(3)` returns `false`. That breaks the claim that every group fits. The line `test fits(3) == true` would reproduce the failure. If the room really has just two seats, the answer is correct and you can write `test fits(3) == false` instead.

## Compare two answers

Suppose two versions of a program count seats differently. Save this one as `first.blasto`.

```blasto
fn seats(kids: u8, adults: u8) -> u8 !pure {
    kids + adults
}

test seats(2, 0) == 2

fn main() {
    print(seats(2, 1))
}
```

```output
3
```

Copy it to `second.blasto` and change `kids + adults` to `kids`. Both versions pass the existing test.

```sh
target/release/blasto explore first.blasto --function seats --against second.blasto
```

For `seats(0, 1)`, the first version returns `1` and the second returns `0`. Should an adult get a seat? The command leaves that choice to you.

```text
test seats(0, 1) == ?
```

Replace `?` with the expected answer before adding the test.

## Limits and results

- Pick a single `!pure` helper with one or two inputs of type `u8`, `u16`, `u32` or `u64`. A rule must return `bool`. With `--against`, use the same function name, input types in order and result type (integer or `bool`). Parameter names can differ.
- `--max N` tries each input from 0 through N, inclusive. N defaults to 5 and can be 0 to 15. The largest search covers 256 pairs. Smaller sums come first. Ties favor the smaller first input.
- Each file runs its own existing tests and the full sample on native and WASI. The test harness skips `main`. Zero existing tests are allowed. The report shows the count for each file.
- Exit code 0 means the search found no example in these bounds. This does not prove correctness. A finding or error exits with code 1.
- With `--json`, a completed search reports `schema` 1, `ok`, `status`, `function`, `max`, `cases`, `tests`, `against_tests`, `targets` and `example`. A `counterexample` or `disagreement` has `ok: false` and an example with numeric `inputs`, `call`, `result`, `against_result` and `test`. Results are strings to preserve large integers. Fields for the second file are null in rule mode. `no_counterexample` and `no_difference` have `ok: true` and a null example.
- Errors report `ok: false`, `code` and `message`. Check the helper for `scope` or `signature`. Run `blasto test` on the reported file for `existing_tests`. A crash (`runtime`), conflicting targets (`target_mismatch`) or a source change during the search (`stale`) prevents a result.
