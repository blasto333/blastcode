# Core syntax v2

The [programs in v2](v2.json) show Blasto’s TypeScript-style syntax. The first example takes a name, an invitation and a seat count. With an invitation and two seats available, it prints the guest’s name. The cart example prints `15` for a price of 5 and a quantity of 3.

Use a current source build for the full suite. Source previews after 0.5.0 include [checking prices](../../docs/language/syntax.md#check-some-or-all-prices) with `some` and `every`, [picking a snack](../../examples/pick-snack.blasto) with `find` and [turning a number into text](../../docs/language/syntax.md#turn-a-number-into-text) with `toString`.

Use the source build below for [sharing a public calculation](../../docs/language/syntax.md#share-a-public-calculation), [importing a local calculation](../../docs/language/syntax.md#import-a-local-calculation), [finding the latest price](../../docs/language/syntax.md#find-the-latest-price) and [limiting a GET input](../../docs/language/web.md#limit-a-get-input). Released 0.5.0 lacks `export`, local imports, `findLast` and lower limits on GET inputs.

## What the examples protect

Each accepted program must print the same answer on native Linux and WebAssembly (WASI). The checks cover typed inputs, functions, booleans, strings, arithmetic, namespaces, tests, interfaces, arrays, conditions, assignments and loops. They include early returns, string interpolation and array methods. In the greeting example a missing guest becomes `friend` because the program supplies that fallback. Mixing text and a number with `+` must fail. Rejected programs must fail `check` with the expected error category and source line. Diagnostic wording can improve.

The search cases cover empty lists, the first matching item and what happens when nothing matches. One case puts a zero after the answer. If the search keeps dividing after it knows the result, the program fails. Another checks that a matching `false` counts as a real value.

The [guest list](../../examples/guest-names.blasto) in the source preview after 0.5.0 passes helpers by name. The cases check an empty list with a starting total and reject a local value, a library method, an immediate call and an anonymous function declaration in the callback position.

[The last shopping item](../../docs/language/syntax.md#read-the-last-shopping-item) uses the source preview `.at(-1) ?? "Empty"`. An empty string remains an item. Omitting the fallback or the guard’s `else`, using `?.`, passing a `u32` position or choosing a fallback of the wrong type must fail.

The `findLast` cases distinguish zero from a missing price. One search stops before dividing by zero and skips an out-of-bounds fallback. The compiler rejects a missing fallback, a fallback of the wrong type and a check that returns a number. If a search continues on the next line with `?.cents`, the error belongs on that line. The [CLI tests](../../tests/find_last.rs) also check the column and run the corrected searches.

The GET cases check minimum and maximum syntax in either order. A call inside Blasto can still pass zero to a helper whose route requires at least one. The [catalog checks](../../examples/catalog/check.mjs) exercise requests and browser calls.

The [market example](../../examples/market/) uses a local library for an interface and a calculation. Run the [entry file](../../examples/market/main.blasto) with `3` and expect `375`. The [module tests](../../tests/modules.rs) check which names and paths a program may use.

The cases for [more kinds of values](../../docs/language/types.md) need a source build after 0.6.0. They run floats, bytes, maps, sets, enums, `match` and type parameters. A `match` that forgets a case, a float mixed with a whole number and a map read without a fallback must fail. One case uses the new words as ordinary names.

Three cases need the same source build. One puts [records and lists inside each other](../../docs/language/types.md#put-records-and-lists-inside-each-other) and reads them back from JSON. One uses the newer [list](../../docs/language/syntax.md#sort-group-and-pair-a-list) and [text](../../docs/language/syntax.md#tidy-search-and-line-up-text) methods. One turns a TOML file into [YAML](../../docs/language/core-modules.md#settings-in-yaml). Changing a value inside another one, sorting without keeping the result and using `indexOf` without a fallback must fail.

## Update existing code

Blasto 0.5.0 rejects the 0.4.0 grammar. Keep the `.blasto` extension. Write `function`, spell out `string` and `boolean`, put the result after a colon, and use `return` for values. Use `const` for fixed bindings and `let` for changing values. Print with `console.log`. Use an interface to describe an object. Read the [syntax guide](../../docs/language/syntax.md) for complete examples. The old forms are rejection cases. A file has no switch to opt into an earlier grammar.

The [JSON size check](../../docs/language/syntax.md#check-the-list-size) adds an optional `else (const tooBig)` after a guarded `JSON.parse`. A plain `else` still covers either failure. The [decoder checks](../../tests/decode.mjs) run on native, WASI and browser builds.

Build from current source for the [single ticket](../../examples/read-ticket.blasto) preview after 0.5.0. The cases cover [reading one JSON object](../../docs/language/syntax.md#read-one-ticket-from-json), handling a missing field and rejecting declarations that leave out the expected type or use a number type for the whole object.

## Run the checks

From the repository root, use Rust 1.88 or later, a native linker, Python 3 and Node.js 22 or later. Node hosts the WASI checks.

```sh
rustup target add wasm32-wasip1
cargo build --release --locked
python3 -I tests/syntax.py --blasto target/release/blasto
```

The [runner](../../tests/syntax.py) writes each reviewed program to its own temporary directory. It checks the original bytes after every command. Review new programs before adding them because the runner executes the accepted ones. The [function checks](../../tests/functions.mjs) compare a suggested correction with reviewed source before running it on both targets.

When changing the language, document the migration and keep the expected behavior intact. Add rejection cases for forms the compiler must no longer accept.
