# Find a small example to review

`blasto explore` tries small numbers and shows the first case where a rule is false or two programs give different answers. It works offline, calls no model and never edits either file. You decide what the program should do.

From the checkout, build with `cargo build --release --locked`. You need Rust 1.88 or later, a native linker, the `wasm32-wasip1` target and Node.js 22 or later. Only run trusted files. The command compiles and runs tests directly on your computer.

## Check a rule

Two guests fit in a room. What is the smallest group that does not fit? Save this as `room.blasto`.

```blasto
function fits(guests: u8): boolean {
    return guests <= 2;
}

test(fits(2) === true);

function main(): void {
    console.log(fits(2));
}
```

```output
true
```

```sh
target/release/blasto explore room.blasto --function fits
```

The existing test passes. The command finds that `fits(3)` returns `false`. That breaks the claim that every group fits. The line `test(fits(3) === true);` would reproduce the failure. If the room really has just two seats, the answer is correct and you can write `test(fits(3) === false);` instead.

## Compare two answers

A school is booking bus seats for a trip. Both versions of its booking app count the children. Only one counts the adults riding with them. Save this version as `first.blasto`.

```blasto
function seats(kids: u8, adults: u8): u8 {
    return kids + adults;
}

test(seats(2, 0) === 2);

function main(): void {
    console.log(seats(2, 1));
}
```

```output
3
```

Copy it to `second.blasto` and change `kids + adults` to `kids`. Both versions pass the existing test because it checks two children traveling without adults.

```sh
target/release/blasto explore first.blasto --function seats --against second.blasto
```

For `seats(0, 1)`, the first version returns `1` and the second returns `0`. Should an adult get a seat? The command leaves that choice to you.

```text
test(seats(0, 1) === ?);
```

## Keep the example as a test

The school wants a seat for everyone on board. Even if the only rider is an adult, the app must reserve one seat. Give Blasto that answer and ask it to save the example in a new file.

```sh
target/release/blasto explore first.blasto --function seats --against second.blasto --expect 'seats(0, 1) === 1' --save-as adult.tests
```

Blasto checks both files again. If the first difference is still at `seats(0, 1)`, it saves this one line in `adult.tests`.

```text
test(seats(0, 1) === 1);
```

**The search still exits with code 1** because the programs disagree. Neither program changes. Leave off `--save-as` to preview the test without writing a file.

Now run the same test against both versions.

```sh
target/release/blasto test first.blasto --extra-tests adult.tests
target/release/blasto test second.blasto --extra-tests adult.tests
```

The first version passes both tests. The second passes the original test and fails the new one.

```output
adult.tests:1: seats(0, 1) returned 0, expected 1
1 passed, 1 failed
```

Change `kids` back to `kids + adults` in the second function. Run the test again on your computer and in WebAssembly. Both should report `2 passed, 0 failed`.

```sh
target/release/blasto test second.blasto --extra-tests adult.tests
target/release/blasto test second.blasto --extra-tests adult.tests --target wasm32-wasip1
```

You can also save the room example with `--expect 'fits(3) === false' --save-as room.tests`. The answer comes from the room’s actual size. Blasto leaves that decision to you.

### Try a few more guests

If every adult needs a seat, try zero through three adults. Save this line in `group.tests`.

```text
test.each(0, 4, n => seats(0, n) === n);
```

Run `target/release/blasto test first.blasto --extra-tests group.tests`. You should see five passes, one original test and four new cases. Ranges in both files together can create at most 256 cases.

### Choose who sees the result

- `test --extra-tests` runs locally without AI. A failed test can show its inputs and answers in the terminal or a CI log. With `--json`, a failure in the extra file includes its `file` and `line`. Use `--coverage` to count calls from both sets of tests.
- When checking a proposed fix, use `fix --hidden-tests adult.tests` with your usual fix options to keep the extra test out of the model request. Only a failing test in the program can start a repair. [See how to keep a test private](https://blasto.dev/docs/#try-an-extra-cart-the-model-never-sees).

## Limits and results

- Pick a single value-returning helper with one or two inputs of type `u8`, `u16`, `u32` or `u64`. A rule must return `boolean`. With `--against`, use the same function name, input types in order and result type (integer or `boolean`). Parameter names can differ.
- `--max N` tries each input from 0 through N, inclusive. N defaults to 5 and can be 0 to 15. The largest search covers 256 pairs. Smaller sums come first. Ties favor the smaller first input.
- Each file runs its own existing tests and the full sample on native and WASI. The test harness skips `main`. Zero existing tests are allowed. The report shows the count for each file.
- For `--expect`, copy the first call and give a single answer of the right type, such as `1` or `false`. Omit the word `test`. You can choose an answer that neither version gives. An invalid answer, a different first call or no finding returns `expectation`.
- `explore --save-as` requires `--expect` and a new `.tests` file. Choose an existing folder you control that supports hard links. Blasto refuses to replace a file or symbolic link. With `--json`, check for `example.saved` set to `true` to confirm a save.
- `test --extra-tests` accepts a UTF-8 `.tests` file up to 16 KiB. Use direct calls to value-returning helpers with literal inputs and answers. Run `--doc` and `--isolate` separately.
- Exit code 0 means the search found no example in these bounds. This does not prove correctness. A finding or error exits with code 1.
- With `--json`, a completed search reports `schema` 1, `ok`, `status`, `function`, `max`, `cases`, `tests`, `against_tests`, `targets` and `example`. A `counterexample` or `disagreement` has `ok: false` and an example with numeric `inputs`, `call`, `result`, `against_result` and `test`. Results are strings to preserve large integers. Fields for the second file are null in rule mode. `no_counterexample` and `no_difference` have `ok: true` and a null example.
- Errors report `ok: false`, `code` and `message`. Check the helper for `scope` or `signature`. Run `blasto test` on the reported file for `existing_tests`. A crash (`runtime`), conflicting targets (`target_mismatch`) or a source change during the search (`stale`) prevents a result.
