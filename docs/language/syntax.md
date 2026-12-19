# Blasto syntax

Generate one UTF-8 file with the lowercase extension `.blasto` and exactly one `fn main()`. Check the compiler with `blasto --version`. The published npm package `blasto@0.2.1` supports the core examples below. Top-level `test` declarations and `@GET` routes require the source-only 0.3.0 preview on `main`.

Save one example at a time as `main.blasto`. Run `blasto check main.blasto --json` before `blasto main.blasto`. Each output block shows exact stdout.

```blasto
fn main() {
    let count = 3;
    print("Total cents");
    print(total(count, 125))
}

fn total(count: u16, cents: u32) -> u64 !pure {
    u64(count) * u64(cents)
}
```

```output
Total cents
375
```

## Declarations and statements

Declare helpers in any order. Specify parameter and result types. Calls use positional arguments. Empty parameter lists are valid. Omit trailing commas.

- `main` takes no parameters, result type or purity marker. It executes bindings and print statements in order.
- `let name = expression;` creates an immutable local binding. Its type is inferred. The semicolon is required even on the last binding. A later `let` can shadow a name.
- `print(expression)` writes one value followed by a newline. Separate it from a following statement with a semicolon. The semicolon on a final print is optional.
- A helper contains zero or more bindings followed by exactly one result expression. Leave off the final semicolon. There is no `return` statement.
- Helpers cannot print or call `main`. The optional `!pure` marker follows the result type. A marked helper can still fail on arithmetic errors.

## Names and strings

Identifiers are case-sensitive and match `[A-Za-z_][A-Za-z0-9_]*`. Reserve `fn`, `main`, `let`, `print`, `str`, integer type names and their `checked_` forms. Keywords match whole words, so `mainly` and `letdown` are valid. The parser recognizes `pure` after `!` and `test` at the top level in the preview. Both can also be local names.

Whitespace separates tokens. Newlines do not end statements. Outside strings, `//` starts a comment through the end of the line. In the 0.3.0 source preview, use `///` above a function for documentation.

Use double quotes for `str` literals. Strings hold static text and can pass through helpers. The supported escapes are `\n`, `\r`, `\t`, `\"` and `\\`. Write Unicode directly. Literal line breaks inside quotes are invalid. Braces are ordinary text.

```blasto
fn label(text: str) -> str { text }

fn main() {
    print(label("Box \"A\"\nShelf {2}"))
}
```

```output
Box "A"
Shelf {2}
```

## Integers and evaluation

Write decimal digits without separators, suffixes or base prefixes. Unary minus requires signed integers.

- `u8`, `u16`, `u32` and `u64` hold values from zero through `2^N - 1` for width `N`.
- `i8`, `i16`, `i32` and `i64` hold values from `-2^(N-1)` through `2^(N-1) - 1`. These formulas use mathematical notation. Blasto has no exponent operator.

The surrounding expression, parameter or result type can constrain a literal. Unconstrained integers default to `i32`. Arithmetic operands need matching integer types. Use explicit conversions for mixed widths or signs.

Arguments and operands evaluate left to right. Parentheses group expressions. Unary minus binds most tightly, then `*`, `/` and `%`, then `+` and `-`. Binary operators of equal precedence group left to right. Division truncates toward zero. A nonzero remainder has the dividend's sign.

```blasto
fn main() {
    print(8 + 6 * 2);
    print((8 + 6) * 2);
    print(-13 / 4);
    print(-13 % 4)
}
```

```output
20
28
-3
-1
```

## Checked conversions

Convert with an integer type name or its `checked_` form. Both check the range, so `u8(256)` and `checked_u8(256)` both fail. Overflow, division or remainder by zero, and out-of-range conversions can stop compilation or execution even with `--release`.

Widen operands before multiplying. For discounts from 0 through 100 percent, this example rounds the final price down to whole cents.

```blasto
fn due(cents: u32, pct: u8) -> u32 !pure {
    let remaining = 100 - u64(pct);
    checked_u32(u64(cents) * remaining / 100)
}

fn main() {
    print(due(101, 50));
    print(due(4000000000, 25))
}
```

```output
50
3000000000
```

## Tests in the 0.3.0 source preview

Write `test left == right` at file scope with an optional semicolon. Both expressions must have the same type. Equality is available only here. A normal run checks the tests and executes `main`. Use the source build's `target/release/blasto test main.blasto --json` to run only the tests.

```blasto
test seconds(0) == 0
test seconds(90) == 60 * 90;

fn seconds(minutes: u16) -> u32 !pure {
    u32(minutes) * 60
}

fn main() { print(seconds(90)) }
```

```output
5400
```

## Compact grammar

Quoted tokens are literal. Brackets mark optional parts and braces mark repetition. Omit `test` and `route` for npm 0.2.1. See [HTTP routes](https://blasto.dev/docs/web.md) for allowed paths and types.

```text
file    = { main | helper | test }
main    = "fn" "main" "(" ")" "{" { binding | print ";" } [ print ] "}"
route   = "@GET" path [ "(" name "<=" decimal ")" ] [ "->" identifier ]
helper  = [ route ] "fn" name "(" [ param { "," param } ] ")" "->" type [ "!" "pure" ]
          "{" { binding } expr "}"
param   = name ":" type
type    = integer_type | "str"
binding = "let" name "=" expr ";"
print   = "print" "(" expr ")"
test    = "test" expr "==" expr [ ";" ]
expr    = product { ("+" | "-") product }
product = atom { ("*" | "/" | "%") atom }
atom    = decimal | string | name | "-" atom | "(" expr ")"
        | name "(" [ expr { "," expr } ] ")" | conversion "(" expr ")"
```

## Diagnostics and limits

Read the exit status and JSON from `check`. Success returns `{"ok":true}`. For a `parse` error, inspect the one-based line and column. A `compile` error can point to the start of a statement or declaration, with a null column. Generated names prefix helpers with `f_` and locals with `v_`.

Split complex expressions into bindings. The parser limits each expression to 256 atoms and 64 nesting levels. Avoid invented syntax such as `let x: u32`, `as`, `println!`, `?body` or string interpolation. This subset has no floats, booleans, branching, loops, arrays, imports or package calls.
