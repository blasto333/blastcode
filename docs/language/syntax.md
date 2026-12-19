# Blasto syntax

Three bags hold two apples each. Save this as `main.blasto` and run `blasto run main.blasto`.

```blasto
fn apples(bags: u32, per_bag: u32) -> u32 {
    bags * per_bag
}

fn main() {
    let count = apples(3, 2);
    print(count)
}
```

```output
6
```

`fn` defines a function. The two inputs and the result after `->` are `u32`, a type for whole numbers starting at zero. `let` gives the result a name. `main` runs first.

Save each example separately. Use [Blasto 0.3.0 or later](https://blasto.dev/docs/quickstart.md) for functions with typed arguments and tests. The examples here are checked against 0.4.0.

## Declarations and statements

- Write one `main` function per UTF-8 `.blasto` file. Use `fn main()` when it takes no inputs. Omit the result type and `!pure` on `main`.
- `let count = 3;` sets a value the compiler can type automatically. End each `let` with a semicolon. You can reuse the name with a new `let`.
- `print(count)` writes one value and a newline. Only `main` can print. Separate consecutive statements with semicolons. The final `print` can omit its semicolon.
- Declare helper functions in any order. Give each parameter a unique name and a type. Supply arguments in order. Empty lists are valid. Omit trailing commas.
- A helper can use `let` and must end with one result expression. Omit `return` and the final semicolon. Helpers cannot call `main`. The optional `!pure` marker follows the result type. Arithmetic can still fail in a marked helper.

## Add up a range

**Latest source checkout only.** A staircase needs one block on the first step, two on the next and three on the last. That makes six blocks. Build the compiler with `cargo build --release --locked` and try `target/release/blasto run examples/steps.blasto`.

```blasto
/// Build a staircase with one block on the first step, two on the next, and so on.
fn blocks(steps: u32) -> u32 !pure {
    let mut total = 0;
    for i in 0..steps {
        total = total + (i + 1);
    }
    total
}

test blocks(0) == 0
test blocks(3) == 6

fn main() {
    print(blocks(3))
}
```

```output
6
```

With three steps, `0..steps` gives `0`, `1`, then `2`. Each time through the loop, `i + 1` gives the blocks for that step. The running total changes from `0` to `1`, then `3`, then `6`.

- `let mut` creates a local you can change. An assignment ends with `;` and must keep the same type. Plain `let` names, function inputs and the loop index are read-only.
- A range includes the start and stops before the end. Both ends must have the same integer type. They are evaluated once, left to right. Equal or reversed ends give an empty range.
- Use loops in `main` or in helpers. The index and names declared inside the loop stay inside it. A `!pure` helper can update its own locals. Only `main` can print.
- You can nest loops up to 16 levels. Each program run, individual test or web request allows a total of 1,000,000 iterations across all loops and helper calls. Blasto checks the full range before entering it. Exceeding the remaining limit stops the calculation. A web handler returns HTTP 500. This limits loop iterations only. It cannot bound all work or make untrusted programs safe.
- `fix`, `replay`, `generate` and live hotfixes currently reject files with loops or mutable locals. The compiler can still run tests and report helper coverage.

## Names and strings

A shipping label can span two lines. Use `\n` for a line break and `\"` for a quote.

```blasto
fn main() {
    print("Box \"A\"\nShelf 2")
}
```

```output
Box "A"
Shelf 2
```

Use double quotes for `str`. The supported escapes are `\n`, `\r`, `\t`, `\"` and `\\`. Write Unicode directly. Literal line breaks inside quotes are invalid. Braces print as written.

Names are case-sensitive. Start with an ASCII letter or underscore, then use letters, digits or underscores. Reserve `fn`, `main`, `let`, `print`, `str`, integer type names and their `checked_` forms. The preview also reserves `bool`, `true`, `false`, `if` and `else`. Keywords match whole words. `pure` after `!` and `test` at file scope have special meanings. Both can be local names.

Whitespace separates tokens. Newlines do not end statements. Outside strings, `//` starts a comment through the end of the line. In the preview, `///` above a function adds [documentation](https://blasto.dev/docs/documentation.md).

## Typed arguments in the 0.4.0 source preview

A group of three arrives when four seats are available. The [gate example](https://github.com/blasto333/blasto/blob/main/examples/gate.blasto) takes a name, the available seats and the group size, in that order.

```sh
target/release/blasto run examples/gate.blasto -- Alex 4 3
```

```output
Alex
```

The declaration is `fn main(name: str, seats: u16, group: u16)`. The `--` separates compiler options from program inputs. Try `Alex 2 3` to get `Waitlist`. A saved executable takes the arguments directly.

Use UTF-8 text for `str`, lowercase `true` or `false` for `bool` and decimal digits for integers. Missing, extra or invalid arguments to a parameterized `main` cause exit status 2. A `str` helper can return a string literal or text borrowed from an input.

## Integers and evaluation

Pack seven apples into bags of three. Division gives the number of full bags. The remainder gives the apples left over.

```blasto
fn main() {
    let apples = 7;
    print(apples / 3);
    print(apples % 3)
}
```

```output
2
1
```

Use `u8`, `u16`, `u32` or `u64` for nonnegative numbers. Use `i8`, `i16`, `i32` or `i64` when negative values are possible. The number in the type is its width in bits. For example, `u8` holds 0 through 255 and `i8` holds −128 through 127.

Write decimal digits without separators, suffixes or base prefixes. The surrounding expression, parameter or result can determine a number's type. Otherwise it defaults to `i32`. Arithmetic needs matching types.

Use parentheses to group calculations. Unary minus comes first, then `*`, `/` and `%`, then `+` and `-`. Operators at the same level group left to right. Arguments and operands evaluate left to right. Division truncates toward zero. A nonzero remainder has the sign of the first number.

## Checked conversions

A store has eight books and receives three more. Convert the delivery count to `u32` before adding it to the store total.

```blasto
fn restock(stock: u32, delivery: u8) -> u32 {
    stock + u32(delivery)
}

fn main() {
    print(restock(8, 3))
}
```

```output
11
```

`u32(delivery)` and `checked_u32(delivery)` both check that the value fits. For example, converting a negative number to `u32` fails. Overflow, division or remainder by zero, and invalid conversions can stop compilation or execution even with `--release`.

## Booleans and conditions in the 0.4.0 source preview

Use `if` and `else` to choose a message when a room fills up.

```blasto
fn room(seats: u32, guests: u32) -> str {
    let fits = guests <= seats;
    if fits { "Welcome" } else { "Waitlist" }
}

fn main() {
    print(room(4, 3));
    print(room(2, 3))
}
```

```output
Welcome
Waitlist
```

`fits` has type `bool`. Its value is `true` or `false`. Both branches are required and each contains one expression without a trailing semicolon. Both must give the same type. Only the selected branch runs.

Use `==`, `!=`, `<`, `<=`, `>` or `>=` to compare values of the same type. Arithmetic comes first. Compare two values at a time. Strings compare in dictionary order by their UTF-8 bytes. For booleans, `false` comes before `true`. Printing a boolean uses lowercase text.

Use `if n != 0` to test a number. Boolean arithmetic is unavailable. `u8(fits)` gives 1 for true or 0 for false. A [web handler](https://blasto.dev/docs/web.md) can use booleans internally while keeping its route inputs and result within the supported types.

## Combine conditions

**Latest source checkout.** On a dry weekend or holiday, we go to the park. Change `raining` to `true` and the program prints `Home`.

```blasto
fn main() {
    let raining = false;
    let weekend = true;
    let holiday = false;
    let go_out = !raining && (weekend || holiday);
    print(if go_out { "Park" } else { "Home" })
}
```

```output
Park
```

- `!raining` reverses the answer. It is true when the weather is dry.
- `weekend || holiday` is true when either or both are true.
- `&&` requires both dry weather and a day off.

These operators require `bool` values. Blasto checks the left side first. A false left side skips the right side of `&&`. A true left side skips the right side of `||`. Both sides must still pass type checking.

Use parentheses to group conditions. Without them, `!` applies to the next value first, then come arithmetic, comparisons, `&&` and finally `||`. To reverse a comparison, write `!(guests > seats)`.

## Tests in the 0.4.0 source preview

Each bicycle needs two wheels. Test an empty bike rack and a rack with three bikes.

```blasto
fn wheels(bikes: u32) -> u32 {
    bikes * 2
}

test wheels(0) == 0
test wheels(3) == 6

fn main() {
    print(wheels(3))
}
```

```output
6
```

`blasto run` checks the types of tests and runs `main`. Run `target/release/blasto test main.blasto --json` to execute the tests and skip `main`.

Write `test left == right` outside functions. The semicolon is optional. Both values must have the same type. The outer `==` separates the actual and expected values. Wrap a separate equality in parentheses, as in `test (2 == 3) == false`. Other comparisons work directly, as in `test 2 < 3 == true`.

## Compact grammar

This grammar describes the source preview. Quoted tokens are literal. Brackets mark optional parts and braces mark repetition.

```text
file    = { main | helper | test }
main    = "fn" "main" "(" [ param { "," param } ] ")" block
route   = "@GET" path [ "(" name "<=" decimal ")" ] [ "->" identifier ]
helper  = [ route ] "fn" name "(" [ param { "," param } ] ")" "->" type [ "!" "pure" ]
          "{" { statement } expr "}"
param   = name ":" type
type    = integer_type | "str" | "bool"
block   = "{" { statement | print ";" } [ print ] "}"
statement = binding | name "=" expr ";" | "for" name "in" expr ".." expr block
binding = "let" [ "mut" ] name "=" expr ";"
print   = "print" "(" expr ")"
test    = "test" side "==" side [ ";" ]
side    = side_and { "||" side_and }
side_and = side_cmp { "&&" side_cmp }
side_cmp = sum [ other sum ]
expr    = and { "||" and }
and     = compare { "&&" compare }
compare = sum [ ("==" | other) sum ]
other   = "!=" | "<=" | ">=" | "<" | ">"
sum     = product { ("+" | "-") product }
product = atom { ("*" | "/" | "%") atom }
atom    = decimal | string | "true" | "false" | name | ("-" | "!") atom | "(" expr ")"
        | "if" expr "{" expr "}" "else" "{" expr "}"
        | name "(" [ expr { "," expr } ] ")" | conversion "(" expr ")"
```

## Diagnostics and limits

Read the exit status and JSON from `check`. Success returns `{"ok":true}`. For `parse` errors inspect the one-based line and column. A `compile` error can point to the start of a statement or declaration, with a null column. Generated Rust names prefix helpers with `f_` and locals with `v_`.

The parser limits each expression to 256 atoms and 64 nesting levels. Split complex expressions with `let`. Avoid `let x: u32`, `as`, `println!` and string interpolation. Only the [generation command](https://blasto.dev/docs/generation.md) accepts a missing `?body` expression. This subset has no floats, `while` loops, arrays, import statements or package calls.
