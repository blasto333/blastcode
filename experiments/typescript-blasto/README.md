# TypeScript-style Blasto

See the [four-way results](FOUR-WAY.md) for standard TypeScript and the expanded frontend or the [original study](REPORT.md) for the syntax and library comparison.

Five items at three dollars each cost 15 dollars. [total.ts](examples/total.ts) prints `15` on Linux and WebAssembly.

```ts
function total(price: u32, quantity: u32): u32 {
    return price * quantity;
}

function main(price: u32, quantity: u32): void {
    console.log(total(price, quantity));
}
```

This is an opt-in source experiment. Only the commands below read this spelling. Existing `.blasto` files, the compiler, its packages and the public language guide are unchanged. No model is involved in building a program.

## Try it

From the repository root, use Rust 1.88+ with a native linker and Node 22+.

```sh
rustup target add wasm32-wasip1
cargo build --release --locked
cd experiments/typescript-blasto
npm ci --ignore-scripts
node cli.mjs check examples/total.ts
node cli.mjs lower examples/total.ts
out=$(mktemp -d)
node cli.mjs build examples/total.ts -o "$out/total"
"$out/total" 5 3
node cli.mjs build examples/total.ts --target wasm32-wasip1 -o "$out/total.wasm"
node ../../tests/wasi.mjs "$out/total.wasm" 5 3
npm test
```

[prices.ts](examples/prices.ts) counts prices at or below a limit. With input `5` it prints `2`. Try changing the list or the limit.

## What works by default

[lower.mjs](lower.mjs) walks the TypeScript parser's syntax tree and writes a Blasto program. It reads one file without resolving imports or generating JavaScript. The version of TypeScript is locked here only. Use `lower` to inspect that translation. Use `check` or `build` for the actual Blasto type and safety checks. The CLI uses the release compiler in this checkout and removes its temporary source. Syntax errors point to the original token. Blasto errors point to the start of the corresponding statement or declaration, including when several share a line. Toolchain failures and runtime panics can still refer to generated code.

- Give `main` typed scalar arguments in command-line order and a `void` result. Only `main` prints. A helper takes scalars or read-only arrays, may have statements and ends with one explicit `return` of a scalar.
- Use `const` for a binding, `let` for a mutable local and an optional type after the name. Initialize each separately. Parameters and iteration variables are read-only. Names are simple ASCII identifiers. Avoid shadowing, Blasto keywords, `console`, `text`, `print`, `len` and the internal `__ts` prefix.
- Use `boolean`, `string` and exact integers `u8`, `u16`, `u32`, `u64`, `i8`, `i16`, `i32`, `i64`. Annotations go through to Blasto. Literal integers are copied as decimal digits, including beyond JavaScript's safe integer range. Arithmetic checks overflow and division by zero. Integer division truncates toward zero. No floating point, implicit conversion, string addition or truthiness. Use `===`, `!==`, boolean operators, comparisons, `if` / `else` and ternaries.
- Iterate with `for (const item of items)`, `for (let i = 0; i < n; i++)` or `while (condition)`. Counted loops recheck the condition after each update. Assignment, arithmetic compound assignment and standalone increments work on mutable locals. Use `break` in loops and `continue` except in counted loops. Blasto's shared limit is one million iterations.
- Use homogeneous lists. Inferred literals have 1–64 items. Typed local literals such as `const names: string[] = [];` build a checked Blasto list with up to 1,024 items. No indexed updates or JavaScript reference semantics. Fixed arrays compare by value. Write `items[i] ?? fallback` for a named list and a `u32` index. Only a missing item evaluates the fallback. Zero, false and empty text survive. Bare indexing is rejected.
- Imports, classes, async code, closures, generics, casts, destructuring, optional chaining, objects, interpolated templates, early returns and arbitrary JavaScript APIs are outside this subset. Unsupported operations fail during parsing, lowering or checking. Blasto checks the types. This is a dialect and some inputs would fail TypeScript's own checks.

## Try the expanded frontend

With `--expanded`, [greeting.ts](examples/greeting.ts) prints `Welcome, Pat!` for a name surrounded by spaces and `Welcome!` for an empty name. This option applies to `lower`, `check` and `build`. It stays off by default.

```sh
out=$(mktemp -d)
node cli.mjs build examples/greeting.ts --expanded -o "$out/greeting"
"$out/greeting" ' Pat '
"$out/greeting" ''
```

- Return early from branches or loops. Every path in a scalar helper must return a value. A loop alone may run zero times. The translation records the result once, exits enclosing loops and skips later statements.
- A `void` function can print, use bare `return` and call another `void` function as a statement. The frontend expands these calls in private scopes in `main`, evaluating scalar arguments once in order. It rejects recursion, unused void helpers and more than 64 expanded calls.
- Use template strings with scalar expressions and `+` or `+=` for text. Blasto checks arithmetic before converting numbers to text. The familiar API also accepts `words.join("")` for string arrays. String length counts Unicode scalars, so one emoji can count as one where JavaScript would count two UTF-16 code units.
- `==` and `!=` still require matching types. Helpers, library names and variables use separate namespaces. In `const total = total(n)`, the call selects the helper. A local named `console` does not change what `console.log` means. Local shadowing, implicit numeric conversions, arbitrary JavaScript and missing array reads without a fallback remain unsupported.

## Two ways to call the same library

Choose `--api syntax` for the Blasto names or `--api familiar` (default here) for the right column. Both use Blasto semantics.

| Blasto library | Familiar API |
| --- | --- |
| `print(a, b)` | `console.log(a, b)` |
| `len(items)` | `items.length` |
| `text.trim(s)` | `s.trim()` |
| `text.upper(s)`, `text.lower(s)` | `s.toUpperCase()`, `s.toLowerCase()` |
| `text.contains(s, part)` | `s.includes(part)` |
| `text.starts_with(s, part)`, `text.ends_with(s, part)` | `s.startsWith(part)`, `s.endsWith(part)` |
| `text.replace(s, from, to)` | `s.replaceAll(from, to)` |
| `text.repeat(s, n)` | `s.repeat(n)` |

Output joins arguments with **no extra spaces** and adds one newline. Case changes are ASCII only. Trimming follows Blasto's whitespace set. Replacement is literal and an empty search leaves the string unchanged. The syntax arm also exposes `text.join`, `bytes`, `chars`, `slice`, `strip_prefix` and `strip_suffix` under `text`. See the [library limits](../../docs/language/syntax.md).

See the [held-out study](study/README.md) for the prompts, task definitions, local model settings, review gate and scoring commands.
