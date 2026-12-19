# Fix a compiler error

Run `blasto check main.blasto` to check your file without running the program. Start with the first error, make one change and check again.

The source preview after 0.4.0 adds a short hint and a link when Blasto recognizes a specific mistake. It chooses the hint locally. It never opens the link, calls a model or edits your source.

In the development build, [preview a compiler suggestion](https://blasto.dev/docs/#preview-a-compiler-suggestion) with `target/release/blasto check main.blasto --json --suggest`. You choose whether to use it.

## File extension

Save the program as plain text with the lowercase extension `.blasto`. If your editor adds `.txt`, rename `main.blasto.txt` to `main.blasto`. Run `blasto check main.blasto` from the same folder.

## Missing main

A helper can pass its tests and still leave you without a program to run. Add one `fn main`. Call the helper there and print the answer.

```blasto
fn next(stop: u32) -> u32 !pure {
    stop + 1
}

test next(4) == 5

fn main() {
    print(next(4))
}
```

```output
5
```

## Finish a helper

If a helper ends with `return total;`, try writing just `total` on the last line. Blasto uses the final expression as the answer. Here a box holds six cups. Two boxes hold twelve.

```blasto
fn cups(boxes: u32) -> u32 {
    let total = boxes * 6;
    total
}

fn main() {
    print(cups(2))
}
```

```output
12
```

The source preview can suggest this edit for a single name at the end of a plain helper. It skips early exits, routes, namespaced helpers and ambiguous uses of `return` as a name. Check your answer with a test. For example, adding six to two would also compile.

## Missing semicolon

Writing a card? To put the message below a name, use two `print` calls. End the first one with a semicolon.

```blasto
fn main() {
    print("Sam");
    print("Happy birthday!")
}
```

```output
Sam
Happy birthday!
```

In the source preview, `check --json --suggest` can suggest the missing semicolon between consecutive `print` calls on separate lines in the same block. It can also finish a `let` before another `let` or a `print` on the next line. Comments stay in place. Blasto checks the whole copy before offering an edit. You can [save the suggestion in a new file](https://blasto.dev/docs/#save-a-suggested-fix).

Look just before the reported position. End each `let`, assignment, `break` and `continue` with `;`. Put a semicolon between two `print` statements too. The last `print` in a block can omit it.

```blasto
fn main() {
    let seats = 4;
    print(seats)
}
```

```output
4
```

## Choose one of three values

With one seat left, the sign reads `Last seat`. When an `if` gives `sign` a value, put the second `if` inside the braces of the first `else`.

```blasto
fn main() {
    let seats = 1;
    let sign = if seats == 0 { "Full" } else { if seats == 1 { "Last seat" } else { "Open" } };
    print(sign)
}
```

```output
Last seat
```

In the source preview after 0.4.0, [`check --json --suggest`](https://blasto.dev/docs/#preview-a-compiler-suggestion) can suggest those braces if you wrote `else if` on one line with a final `else`. You can still use `else if` directly when each branch runs statements such as `print`.

## Changing a value

If a number can change, declare it with `let mut`. Add one with `count = count + 1;`. For a parameter or loop item, change a local copy instead. Here three people arrive and one more joins them.

```blasto
fn main() {
    let mut count = 3;
    count = count + 1;
    print(count)
}
```

```output
4
```

## Text functions

**Source preview after 0.4.0.** Count the letters in `"Café"` and you get four. Storing that word takes five bytes in UTF-8. Use `text.chars` to count Unicode scalar values and `text.bytes` to count bytes.

```blasto
fn main() {
    let word = "Café";
    print(text.chars(word));
    print(text.bytes(word))
}
```

```output
4
5
```

To turn `"Jo"` into `"JO"`, use `text.upper(name)`. For `"jo"`, use `text.lower(name)`. These functions change the letters A through Z and leave accented letters alone. Use `text.trim(name)` to remove spaces at either end.

A call such as `name.upper()` looks for a separate function in a namespace. Blasto can recognize [several familiar spellings](https://blasto.dev/docs/#preview-a-compiler-suggestion), including `name.strip()` and `name.startsWith("A")`. If Blasto cannot find that function, `check --json --suggest` can show the library call on a copy. For more examples, run `blasto doc --builtins` from the development build.

Use `text.replace(name, "_", " ")` to turn `"Blue_Sky"` into `"Blue Sky"`. If a model writes `name.replace('_', ' ')`, the preview can suggest the corrected call. Blasto still requires double quotes for text.

## Missing `in`

Put `in` after the name you give each item. Use `for price in prices` for a list or `for seat in 1..4` for seats 1, 2 and 3.

## Loop control

Use `continue;` to skip one turn or `break;` to stop the nearest loop. Both belong inside a `for` or `while` loop. Check for a closing brace that ends the loop too soon.

Seat 2 is taken. Skip it and print the two free seats.

```blasto
fn main() {
    for seat in 1..4 {
        if seat == 2 {
            continue;
        }
        print(seat)
    }
}
```

```output
1
3
```

## Test equality

Use one equals sign in `let seats = 4;` and two in `test 3 + 1 == 4`. Write tests outside functions. Run `blasto test main.blasto` to check the answers.

## Missing expression

`?body` marks unfinished code. Replace it with a value or calculation. For example, if a function needs to count every guest and guide, use `guests + guides` when both parameters have the same integer type.

## Unknown field

In the latest source after 0.4.0, a record can keep a product’s name and price together. If `tea.cost` fails, find `record Product` in the file and check its field names. The [menu](https://github.com/blasto333/blasto/blob/main/examples/products.blasto) calls this field `price`, so write `tea.price`.

## Unknown name

Check spelling and capitalization. The compiler can show `v_seats` for the value `seats` and `f_total` for the function `total`. Use the original names in your program. Declare a local value before using it. A helper function can appear anywhere in the file.

## Type mismatch

Compare the expected type with the one the compiler found. If a function expects a `u32` and you have a `u8` called `count`, pass `u32(count)`. A conversion fails if the value is outside the new type's range. See [checked conversions](language/syntax.md#checked-conversions).

## Reading JSON

Use `blasto check main.blasto --json`. A successful check still prints `{"ok":true}`. A recognized error adds two optional strings, `hint` and `docs`. Both come from a fixed list. Existing fields such as `file` and `message` can still include local paths and names. Use the exit status and `code` to decide how to handle errors. Hints may be absent, including when the underlying compiler uses different wording.
