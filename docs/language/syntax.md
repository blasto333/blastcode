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

Save each example separately. Use [Blasto 0.3.0 or later](https://blasto.dev/docs/quickstart.md) for functions with typed arguments and tests. Sections marked **after 0.4.0** need the latest [source checkout](https://github.com/blasto333/blasto). Build with `cargo build --release --locked` and use `target/release/blasto run main.blasto`.

## Declarations and statements

- Write one `main` function per UTF-8 `.blasto` file. Use `fn main()` when it takes no inputs. Omit the result type and `!pure` on `main`.
- `let count = 3;` sets a value the compiler can type automatically. End each `let` with a semicolon. You can reuse the name with a new `let`.
- `print(count)` writes one value and a newline. Only `main` can print. End each `print` with a semicolon unless it comes just before `}`.
- Declare helper functions in any order. Give each parameter a unique name and a type. Supply arguments in order. A function can take no arguments. Omit trailing commas.
- A helper can use `let` and must end with one result expression. Omit `return` and the final semicolon. Helpers cannot call `main`. The `!pure` marker goes after the result type. It is required for web handlers, helpers that take a list and helpers that take or return a whole record. Arithmetic can still fail in a marked helper.

## Give a local value a type

**Source preview after 0.4.0.** Two tickets at $4 each cost $8. The ticket count is a whole number. Blasto can work out the type of the total from the calculation.

```blasto
fn main() {
    let tickets: u32 = 2;
    let total = tickets * 4;
    print("Total $", total)
}
```

```output
Total $8
```

Start with `let`. Add `: type` when you need to check a particular type. Use `let mut tickets: u32 = 2;` if the count can change later. Integers, `str` and `bool` use the same names as function inputs. A type checks the value. To turn text such as `"2"` into a number, use [a checked conversion](https://blasto.dev/docs/#read-a-number-from-text).

## Print a label and a number

**Source preview after 0.4.0.** Print a bus stop sign. The number can stay a number.

```blasto
fn main() {
    let stop = 7;
    print("Stop ", stop, " is open")
}
```

```output
Stop 7 is open
```

Separate the pieces with commas. Blasto prints them from left to right and adds one newline at the end. It adds no spaces. Keep spaces in the quoted text.

Use 1 to 64 pieces of text, whole numbers or booleans. Leave off the final comma. Braces like `{}` print as written. To save a combined string for later, use `text.join` with a list of strings.

## Add up a list of prices

**Source experiment after 0.4.0.** Three items cost $4, $5 and $6. Add each price to a running total. The result is $15.

```blasto
fn main() {
    let prices = [4, 5, 6];
    let mut total = 0;
    for i in 0..len(prices) {
        total = total + prices[i];
    }
    print(total)
}
```

```output
15
```

- `prices[0]` is the first price, 4. `len(prices)` is the number of prices, 3.
- `0..3` visits positions 0, 1 and 2. It stops before 3.
- `let mut` lets the total change. It goes from 0 to 4, then 9, then 15. Add another price inside the brackets and the same loop picks it up.

### Check each price

**Latest source after 0.4.0 only.** How many menu items cost $5 or less? The $4 and $5 items qualify, so [this example](https://github.com/blasto333/blasto/blob/main/examples/affordable.blasto) prints `2`.

```blasto
/// Count menu items that cost at most the given amount.
/// test affordable(5) == 2
fn affordable(limit: u32) -> u32 !pure {
    let prices = [4, 5, 6];
    let mut count = 0;
    for price in prices {
        if price <= limit {
            count = count + 1;
        }
    }
    count
}

test affordable(3) == 0
test affordable(6) == 3

fn main() {
    print(affordable(5))
}
```

```output
2
```

- `for price in prices` gives you each price in order. You can also write `for price in [4, 5, 6]`. Use a [range](https://github.com/blasto333/blasto/blob/main/examples/order.blasto) when you need the positions.
- If you leave out `in` or the opening `{`, `check` shows a working loop. Look just before the position it reports. In `main`, `for seat in 1..4 { print(seat) }` prints 1, 2 and 3 on separate lines.
- The `if` block adds one to the count only when the price is within your limit. A block can contain several statements. Use `else if` to try another condition and `else` for everything left over. Both are optional here.
- Use these blocks in `main`, helpers and loops. Leave off the semicolon after a block. The helper ends with `count` as its result.

### Repeat while a condition is true

**Latest source after 0.4.0 only.** Count down from three. When the count reaches zero, print `Go!`.

```blasto
fn main() {
    let mut seconds = 3;
    while seconds > 0 {
        print(seconds);
        seconds = seconds - 1;
    }
    print("Go!")
}
```

```output
3
2
1
Go!
```

A `while` loop checks its condition before each turn. Start at zero and you see only `Go!`. Both plain `if` and `while` require a boolean.

Inside a `for` or `while` loop, `continue;` skips to the next turn and `break;` ends the nearest loop. For example, `if price > limit { continue; }` skips a price you cannot afford.

### Fixed lists

A fixed list such as `let prices = [4, 5, 6];` holds 1 to 64 values of the same type. A file can use up to 1,024 items across all fixed list literals. Use a fixed list when the items stay the same. For a list that starts empty, see **Grow a shopping list** below.

To choose between two lists, give each list a name first. For example, use `let small = [1]; let large = [2, 3];` and then `total(if ready { large } else { small })`. This works even when the lists have different lengths.

Positions and lengths use `u32`. When a position might be missing, write `if let price = prices[i] { price } else { 0 }` to choose a fallback. A plain `prices[i]` stops the calculation if the position is missing, even with `--release`. A helper named `len` overrides the built-in. See the [menu example](https://github.com/blasto333/blasto/blob/main/examples/lists.blasto).

### Pass a list to a function

**Source preview after 0.4.0.** A $4 sandwich, a $3 drink and a $2 cookie cost $9. Use [the same function](https://github.com/blasto333/blasto/blob/main/examples/prices.blasto) for a different order by changing the list.

```blasto
/// Add the prices in any order.
fn total(prices: [u32]) -> u32 !pure {
    let mut sum = 0;
    for price in prices {
        sum = sum + price;
    }
    sum
}

test total([4, 3, 2]) == 9
test total([5, 3]) == 8

fn main() {
    print(total([4, 3, 2]))
}
```

```output
9
```

- `prices: [u32]` means the function can read a list of whole numbers. It works with a fixed list, a growable list or values written directly in the call. The second test checks an order with just two items.
- Blasto passes a read-only view. The call does not copy the whole list. After the call, the original owner can still add, change or remove items in a growable list.
- Mark the function `!pure`. You can also pass a list of strings, booleans or records. Write tests directly in the file. Automatic expression repair skips files with list parameters.
- A helper can read a list internally even when your program starts in `main`, a web route or a JavaScript call. Those entry points still take individual values.

### Include the last number

**Source preview after 0.4.0.** Print seat numbers 1 through 3. The equals sign in `1..=3` includes the last seat.

```blasto
fn main() {
    for seat in 1..=3 {
        print(seat);
    }
}
```

```output
1
2
3
```

Run `target/release/blasto examples/seat-numbers.blasto`. Change the range to `1..3` in a copy and it prints only 1 and 2.

### Ranges and assignments

- A `for` loop reads its list or range once. Both ends of a range must have the same integer type. Blasto reads them left to right. A reversed range runs zero times. With equal ends, `3..3` runs zero times and `3..=3` runs once.
- End assignments with `;` and keep the same type. Plain `let` names, parameters and loop variables are read-only. Use `set` to replace an item in a growable list. Names declared in a loop or branch stay inside it. A `!pure` helper can update its own locals.

### Loop limits

- Each run, test or web request gets 1,000,000 iterations across all loops and helper calls. A `for` loop counts the entire range or list before it starts, even if you use `break;`. A `while` loop counts one iteration each time it enters the body. Exceeding the limit stops the calculation. A web handler returns HTTP 500.
- You can nest statement blocks 32 levels deep, including up to 16 loops. Each `else if` counts as another level.
- Files with loops or mutable locals support tests and coverage. The current `fix`, `replay`, `generate` and live hotfix commands reject them.

## Keep a name and price together with records

**Latest source after 0.4.0 only.** Tea costs $4 and soup costs $5. [This lunch order](https://github.com/blasto333/blasto/blob/main/examples/products.blasto) prints `9`. A **record** keeps each item’s name and price together.

```blasto
record Product { name: str, price: u32 }

/// Add the prices of tea and soup.
/// test lunch(5) == 9
fn lunch(soup_price: u32) -> u32 !pure {
    let tea = Product(name: "Tea", price: 4);
    let soup = Product(name: "Soup", price: soup_price);
    let mut total = 0;
    for item in [tea, soup] {
        total = total + item.price;
    }
    total
}

test lunch(3) == 7
test lunch(5) == 9

fn main() {
    print(lunch(5))
}
```

```output
9
```

- `Product` describes the two fields. Give each field a value exactly once, in either order. Read `tea.name` to get `"Tea"` or `tea.price` to get `4`.
- If you write `prcie`, `check` can suggest `price` when it is the only close match you have yet to use. For a repeated field, remove the extra name and value. For missing fields, replace the example values in the message with your own.
- You can loop over a fixed or growable list of products. Use a plain variable before the dot. To read the first price in a list called `menu`, write `let first = menu[0];` and then use `first.price`.
- For HTML, give the field a local name first. Write `let label = tea.name;` and use `html.template("<p>{{ label }}</p>")`.

### Pass a record to a helper

**Latest source after 0.4.0 only.** [This menu](https://github.com/blasto333/blasto/blob/main/examples/tea.blasto) prints `Tea` and its price, `4`. One helper makes a product. The other reads its price.

```blasto
record Product { name: str, price: u32 }

/// Make one menu item.
fn tea() -> Product !pure {
    Product(name: "Tea", price: 4)
}

/// Read the price of any menu item.
fn price(item: Product) -> u32 !pure {
    item.price
}

test price(tea()) == 4

fn main() {
    let drink = tea();
    print(drink.name);
    print(price(drink))
}
```

```output
Tea
4
```

- `-> Product` means `tea()` returns the whole product. Give it a name with `let drink = tea();` before reading `drink.name`.
- `item: Product` means `price` takes a product. The original stays unchanged. When you write `price(drink)`, the function reads the price without copying the name. Blasto handles this for you.
- Mark both helpers `!pure`. Your `main` function, `@GET` handlers and functions exposed to JavaScript can call these helpers. They cannot take or return whole records themselves.

### Record limits

Start each record type name with `A` through `Z`. Give it a different name from any helper. A file can declare up to 32 record types, each with 1 to 16 read-only fields. Each field holds an integer, a string or a boolean. Records cannot contain other records.

For `suggest-tests`, choose a helper that takes individual values and returns one. You can write tests for record helpers directly, as in `test price(tea()) == 4`. Automatic repair is unavailable in files that declare records.

## Grow a shopping list

**Latest source after 0.4.0 only.** You put two cartons of milk on your [shopping list](https://github.com/blasto333/blasto/blob/main/examples/groceries.blasto). You check off the second carton and remove the first. Is the remaining carton checked off? The program prints `true`.

```blasto
record Item { name: str, bought: bool }

/// Check off the second carton and remove the first.
fn milk_bought() -> bool !pure {
    let mut cart: [Item] = [];
    let milk = Item(name: "Milk", bought: false);
    cart.push(milk);
    cart.push(milk);
    cart.set(1, Item(name: "Milk", bought: true));
    cart.remove(0);
    let remaining = cart[0];
    remaining.bought
}

test milk_bought() == true

fn main() {
    print(milk_bought())
}
```

```output
true
```

- `let mut cart: [Item] = [];` starts an empty list. The brackets around `Item` tell Blasto what the list can hold.
- `push` adds one item at the end. The two cartons have the same name, so use their positions to tell them apart. Positions start at zero.
- `set(1, ...)` replaces the second item with a checked one. Each record stays read-only.
- `remove(0)` takes out the first carton. The second carton moves to position `0`.
- If you write `cart.set(1)`, `check` shows `cart.set(index, value)`. Give the position and the new item. Blasto also shows the expected arguments for `push` and `remove`, including inside `if try`.

### Growable list limits

- Use one item type per list. Choose an integer type, `str`, `bool` or a record. A [helper can read a list](#pass-a-list-to-a-function). You cannot nest lists, store them in record fields or return them from functions.
- Each growable list holds up to 1,024 items and 1 MiB of UTF-8 text in total, including text in record fields. Removing an item frees its place and its share of the text limit. A plain update stops the calculation when it exceeds either limit.
- Read `len(cart)` for the current count. Use `if let item = cart[i]` when an item might be missing. It also works on a read-only view. A plain `cart[i]`, `set` or `remove` stops the calculation if the position is missing.
- Use `for` or `json.encode` with either kind of list. A list of strings also works with `text.join` and template loops.
- `let view = cart;` gives you a read-only view. Finish using it before changing `cart`. Finish a loop over the list before changing its contents.

## Keep the list after a failed edit

**Source preview after 0.4.0.** You have one item in your cart. Someone tries to remove the second item. [This program](https://github.com/blasto333/blasto/blob/main/examples/remove-item.blasto) explains what happened and shows that the milk is still there.

```blasto
fn main() {
    let mut cart: [str] = [];
    cart.push("Milk");

    if try cart.remove(1) {
        print("Removed.")
    } else {
        print("No second item.")
    }
    print(json.encode(cart))
}
```

```output
No second item.
["Milk"]
```

Change `1` to `0` to remove the first item. Now you see `Removed.` and an empty list, `[]`.

- `if try` attempts one edit. The first block runs after success. The final `else` block handles failure with the list unchanged.
- Use `push` when the list might be full, `set` when a replacement might be too large or the item might be missing, and `remove` when the position might be missing.
- Write the edit as a statement on the original mutable list. You cannot put it inside a calculation or change the list during a loop over it. Check the inputs separately. If calculating the position fails, the edit never starts.

## Reopen a saved list

**Source preview after 0.4.0.** Yesterday you wrote down milk. Today you want to add bread. The saved text `["Milk"]` is a list written as JSON.

```blasto
/// Add bread to the groceries we saved yesterday.
fn add_bread(saved: str) -> str !pure {
    let mut cart: [str] = json.decode(saved);
    cart.push("Bread");
    json.encode(cart)
}

test add_bread("[]") == """["Bread"]"""
test add_bread("""["Milk"]""") == """["Milk","Bread"]"""

fn main() {
    print(add_bread("""["Milk"]"""))
}
```

```output
["Milk","Bread"]
```

1. `json.decode(saved)` reads the text. The `[str]` in the declaration means every item must be a string.
2. `cart.push("Bread");` adds bread at the end.
3. `json.encode(cart)` turns the updated list back into text. Your app decides where to save it.

Use `json.decode` only to start a typed, growable list. For a list of records, each object must have every declared field exactly once, in any order. Extra fields, wrong types, out-of-range integers, decimals, `null` and nested lists are rejected. Strings can contain Unicode and JSON escapes.

The input limit is 1 MiB of UTF-8 text including spaces and punctuation. The [list limits](#growable-list-limits) still apply. A browser function accepts up to 4,096 bytes per string input. A plain `let mut` declaration stops the call on invalid data. Use `if let` to decide how to respond. Keep the original until the call succeeds. This [example](https://github.com/blasto333/blasto/blob/main/examples/reload.blasto) reads text you pass in and never opens a file.

### Find a mistake in a saved list

In a native or WASI command, a plain `json.decode` stops at the first problem. For example, [try a number instead of a name](https://blasto.dev/docs/#find-the-bad-item). The message counts items from 1. List access in your code still starts at 0.

For records, Blasto can name a missing or repeated field and say which field needs a different value. It uses names from your program. It leaves out values and unknown names from the file. A problem with the whole list, such as a missing opening bracket, has no item number.

Use `if let` for your own response. The failure branch runs quietly. It can [check whether the list was too big](https://blasto.dev/docs/#check-the-list-size). A browser call without a check can throw a generic error.

## Handle a damaged list

**Source preview after 0.4.0.** An empty list is fine. A file with a missing closing bracket needs attention. Try the [first item example](https://github.com/blasto333/blasto/blob/main/examples/first-item.blasto) to see the difference.

```blasto
/// Show the first item, or explain why there is none.
fn first_item(saved: str) -> str !pure {
    if let items: [str] = json.decode(saved) {
        if let first = items[0] { first } else { "Your list is empty." }
    } else {
        "Check your list."
    }
}

test first_item("""["Milk","Bread"]""") == "Milk"
test first_item("[]") == "Your list is empty."
test first_item("[") == "Check your list."

fn main() {
    print(first_item("""["Milk","Bread"]"""));
    print(first_item("[]"));
    print(first_item("["))
}
```

```output
Milk
Your list is empty.
Check your list.
```

- The outer `if let` reads the whole list. Invalid JSON, wrong types or too many items take the outer `else` and print `Check your list.` No partial list reaches either block.
- The inner `if let` looks for the first item. It returns `Milk` when the list starts with milk. An empty list takes the inner `else`.
- Each name exists only in its success block. End every `if let` chain with `else`. You can use it as a helper’s result or to choose which statements to run. Use `if let mut` to edit a list created by `json.decode` or `text.split`.
- Each `if let` handles just one operation. Errors while calculating the position or preparing the text still stop the call. A browser or `@stdin` can reject input before your code runs.
- In `main`, `fail("Check your list.");` can end a command with an error. See [how to stop a save](https://blasto.dev/docs/cli.md). Programs using `if let`, `if try` or `fail` stay outside automatic expression repair.

### Check the list size

**Source preview after 0.4.0.** A list of names should contain text. If someone enters a number, ask them to check the names. If the list is too long, ask for a shorter one.

```blasto
fn check_names(saved: str) -> str !pure {
    if let names: [str] = json.decode(saved) {
        "Ready"
    } else (too_big) {
        if too_big { "Try a smaller list." } else { "Check the names." }
    }
}

test check_names("[]") == "Ready"
test check_names("[7]") == "Check the names."

fn main() {
    print(check_names("""["Sam"]"""));
    print(check_names("[7]"))
}
```

```output
Ready
Check the names.
```

The name in `else (too_big)` holds a yes or no answer. Pick your own name and use it only inside that block. The [save example](https://github.com/blasto333/blasto/blob/main/examples/check-list.blasto) uses the same check in `main`.

- `true` means the JSON text exceeded 1 MiB or adding the next item exceeded a list limit. Exactly 1,024 names fit if the text fits.
- `false` means Blasto found bad data, such as a missing bracket or a number in a list of names.

Blasto checks the input size first. Then it reads each item before trying to add it. A bad name at position 1,025 still gives `false`. No partial list is returned. A browser or `@stdin` can reject a large input before the program runs.

Use this optional name only after `if let` with `json.decode`. Keep a plain `else` for one message that covers both cases.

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

Use double quotes for `str`. The supported escapes are `\n`, `\r`, `\t`, `\"` and `\\`. Write Unicode directly. Ordinary strings cannot contain literal line breaks. The development checkout adds block strings in the section on building a web page below. Braces print as written outside `html.template`.

Names are case-sensitive. Start with an ASCII letter or underscore, then use letters, digits or underscores. Reserve `fn`, `main`, `let`, `print`, `str`, integer type names and their `checked_` forms. The preview also reserves `bool`, `true`, `false`, `if` and `else`. Keywords match whole words. `pure` after `!` and `test` at file scope have special meanings. Both can be local names. The words `for`, `in`, `while`, `break`, `continue`, `mut` and `try` have special meanings in statements. A helper or variable can still be called `try`.

Whitespace separates tokens. Newlines do not end statements. Outside strings, `//` starts a comment through the end of the line. In the preview, `///` above a function adds [documentation](https://blasto.dev/docs/documentation.md).

## Typed arguments in 0.4.0

A group of three arrives when four seats are available. The [gate example](https://github.com/blasto333/blasto/blob/main/examples/gate.blasto) takes a name, the available seats and the group size, in that order.

```sh
target/release/blasto run examples/gate.blasto -- Alex 4 3
```

```output
Alex
```

The declaration is `fn main(name: str, seats: u16, group: u16)`. The `--` separates compiler options from program inputs. Try `Alex 2 3` to get `Waitlist`. A saved executable takes the arguments directly.

Use UTF-8 text for `str`, lowercase `true` or `false` for `bool` and decimal digits for integers. Missing, extra or invalid arguments to a parameterized `main` cause exit status 2. A `str` helper can return a string literal or text from an input. The development checkout can also build new strings.

### Read text from a pipe or file

**Source preview after 0.4.0.** A command can pass text to your program through standard input. In `fn main(@stdin saved: str, item: str)`, the first parameter gets the incoming text. The second gets the item you type after the program name. See [add bread to a saved list](https://blasto.dev/docs/cli.md).

- Mark a single `str` parameter of `main` with `@stdin`. Place it anywhere in the argument list. Helpers, tests and web handlers cannot read standard input.
- Blasto checks the other arguments first. It reads until the sender closes the stream and keeps spaces and line breaks. Empty input gives an empty string.
- Redirect a file or pipe text in. A terminal, invalid UTF-8, read error or more than 1 MiB of input stops the command before the body runs. No file path goes to Blasto through `@stdin`.
- Keep files that read standard input out of automatic expression repair.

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

### Read a number from text

**Source preview after 0.4.0.** A customer types a quantity into a form. Accept a whole number or ask them to try again.

```blasto
fn main() {
    let answer = " 12 ";
    if let count = u32(text.trim(answer)) {
        print(count)
    } else {
        print("Enter a whole number.")
    }
}
```

```output
12
```

All eight integer types accept strings of decimal digits from `0` to `9`. Leading zeroes are fine. Signed types accept a leading minus. Empty text, a leading plus, spaces, fractions and numbers outside the type’s range fail. Trim spaces first if you want to accept them. Typed command-line arguments still accept a leading plus.

Use `if let` for input that might be wrong. A direct call such as `u32("12")` stops the program if conversion fails. The error leaves out the input text. AI replacement expressions keep their existing numeric conversions only.

Try [adding expenses from a file](https://github.com/blasto333/blasto/blob/main/examples/expenses.blasto). Each line holds one whole-dollar amount. The program skips blank lines and prints the total only when all entries are valid. It uses a larger type for the total. The example uses [the list limit](https://blasto.dev/docs/#growable-list-limits) of 1,024 parts including blank lines and the empty part after a final newline.

```sh
printf '4\n5\n' | target/release/blasto examples/expenses.blasto
```

This prints `9`. Try changing `5` to `five`. You should see `Check the amount on each line.` and no total.

### Ignore a negative delivery

**Source preview after 0.4.0.** The store starts with eight books. Three more bring the total to eleven. If someone enters a negative delivery, keep the original count.

```blasto
/// Add a delivery only when the count is nonnegative.
fn restock(stock: u32, delivery: i32) -> u32 !pure {
    if let count = u32(delivery) { stock + count } else { stock }
}

test restock(8, 3) == 11
test restock(8, -1) == 8

fn main() {
    print(restock(8, 3));
    print(restock(8, -1))
}
```

```output
11
8
```

When the number fits in `u32`, the first block gets a read-only value called `count`. Otherwise the `else` block runs. This works with every integer type and its `checked_` spelling. The check covers only the conversion. The addition can still overflow.

## Booleans and conditions in 0.4.0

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

`fits` has type `bool`. Its value is `true` or `false`. When `if` chooses a value, both branches are required and each contains one expression without a trailing semicolon. Both must give the same type. Only the selected branch runs.

Use `==`, `!=`, `<`, `<=`, `>` or `>=` to compare values of the same type. Arithmetic comes first. Compare two values at a time. Strings compare in dictionary order by their UTF-8 bytes. For booleans, `false` comes before `true`. Printing a boolean uses lowercase text.

Use `if n != 0` to test a number. Boolean arithmetic is unavailable. `u8(fits)` gives 1 for true or 0 for false. A [web handler](https://blasto.dev/docs/web.md) can use booleans internally while keeping its route inputs and result within the supported types.

## Combine conditions

**Source experiment after 0.4.0.** We go to the park on a day off if it is dry. Change `raining` to `true` and the program prints `Home`.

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

Use parentheses to group conditions. A list lookup comes first. Then come `!` and unary minus, arithmetic, comparisons, `&&` and finally `||`. To reverse a comparison, write `!(guests > seats)`.

## Tests in 0.4.0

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

## Test a rule across several prices

**Source preview after 0.4.0.** If you buy nothing, the cart should cost $0. The [empty cart example](https://github.com/blasto333/blasto/blob/main/examples/empty-cart.blasto) checks that rule for 16 prices.

```blasto
/// A cart with no items costs nothing.
fn total(price: u32, quantity: u32) -> u32 !pure {
    price * quantity
}

test total(2, 2) == 4
test for price in 0..16 {
    total(price, 0) == 0
}

fn main() {
    print(total(5, 0))
}
```

```output
0
```

Run `target/release/blasto test examples/empty-cart.blasto`. Expect `17 passed, 0 failed`. The first test checks two $2 items. The rule checks the empty cart once for each whole-dollar price from $0 through $15. The end of `0..16` is left out. Write `test for price in 0..=15` to check the same 16 prices.

In a copy, change `price * quantity` to `price + quantity`. Two plus two still gives four. The first empty cart that fails is `total(1, 0)`. Blasto shows which calls failed and points back to the rule. A [suggested fix](https://blasto.dev/docs/#keep-a-rule-during-a-fix) must pass every case. The checks cover the prices you chose. They say nothing about $16 or higher.

For a helper that returns an uppercase label for each box, `test for n in 1..3 { label("tea", n) == "TEA" }` checks boxes 1 and 2. You can use double-quoted text both as an input and as the expected answer.

### Limits for test ranges

- Use one direct call to a helper in this file. Use the range variable in at least one argument. Each argument and the expected answer can be that variable, a nonnegative whole number, a boolean or double-quoted text. Use ordinary tests for block strings and calculations. Keep the comparison within 512 bytes.
- Use two nonnegative whole numbers that fit in `u64`. A test range needs at least one value. For `..` the end must be greater than the start. With `..=` they can be equal. Every call and answer must fit the helper’s types. All ranges together can produce up to 256 cases, including any hidden ranges. Ordinary tests do not count toward this limit.
- Each value counts as one test in `test --json`, `test --coverage` and `doc --affected`. Run `test` to check the range. `test --doc` runs examples in comments separately. Like other tests, a range adds no work to a running app.

## Group helpers with namespaces

**Latest source after 0.4.0 only.** Two books cost $10. With delivery, the bill comes to $12. In [totals.blasto](https://github.com/blasto333/blasto/blob/main/examples/totals.blasto), both helpers use the short name `total`. The part before the dot tells you which total you’re asking for.

```blasto
/// Each book costs $5.
fn cart.total(books: u32) -> u32 !pure {
    books * 5
}

/// Add $2 for delivery.
/// test invoice.total(1) == 7
fn invoice.total(books: u32) -> u32 !pure {
    cart.total(books) + 2
}

test cart.total(2) == 10
test invoice.total(2) == 12

fn main() {
    print(cart.total(2));
    print(invoice.total(2))
}
```

```output
10
12
```

- `cart` and `invoice` are **namespaces**. Write one prefix and one dot, with no spaces around the dot. Use the full name in every call and test, even inside the same namespace.
- Define each helper in the same file. No import is needed. Blasto reserves the prefixes `html`, `text`, `math` and `json` for built-in functions.
- Keep plain names for `main`, `@GET` handlers and functions exposed to JavaScript. They can call helpers such as `invoice.total`. AI repairs cannot yet target a helper with a dotted name.

## Built-in functions

**Development checkout after 0.4.0.** Use `target/release/blasto` for the examples. Run `target/release/blasto doc --builtins` to list the functions and examples in your build. For HTML templates, try [shops.blasto](https://github.com/blasto333/blasto/blob/main/examples/shops.blasto).

Send a list of three prices as JSON. Blasto creates a string containing the prices. The same code runs on your computer or in WebAssembly.

```blasto
fn main() {
    let prices = [4, 3, 2];
    print(json.encode(prices))
}
```

```output
[4,3,2]
```

`json.encode` accepts strings, integers and booleans. It can also encode fixed and growable lists of those values. It writes compact JSON. Slashes and non-ASCII letters use escapes, matching the default PHP encoder on the [supported inputs](https://blasto.dev/docs/migration.md). Floating point numbers and custom encoding options are unavailable.

**Latest source after 0.4.0 only.** You can also send a record or a list of records. The fields appear in the order you declared them. Here, `name` still comes first in the JSON even though we filled in the price first.

```blasto
record Product { name: str, price: u32 }

fn main() {
    let tea = Product(price: 4, name: "Tea");
    print(json.encode(tea))
}
```

```output
{"name":"Tea","price":4}
```

### Build a web page

**Latest source after 0.4.0 only.** Give **Tea & Cake** a heading. The browser shows the shop name with an ampersand. In the HTML you’ll see `&amp;` because Blasto escapes the name automatically.

```blasto
fn main() {
    let shop = "Tea & Cake";
    print(html.template("<h1>{{ shop }}</h1>"))
}
```

```output
<h1>Tea &amp; Cake</h1>
```

### HTML templates

With the development compiler, use `html.template` in any `.blasto` file. No import, special extension or template flag is needed. Put the HTML in ordinary or triple quotes. The compiler checks the names. The result is a string you can return, save or print.

The same template syntax works on the command line, in the browser, on a standalone server, in a Cloudflare Worker and in CGI. An `@GET` handler returns the string inside JSON. To build a complete HTML page, print the result at build time like the [ticket desk](https://github.com/blasto333/blasto/blob/main/examples/browser/page.blasto).

- `{{ shop }}` fills in a string, whole number or boolean. Blasto escapes `&`, `<`, `>` and both kinds of quotes once. Pass the original value.
- Use one name at a time. Do calculations and call functions in Blasto first, then use the result’s name in the template.
- Keep tags and quoted attributes fixed. Use placeholders only for visible text. Keep scripts and styles separate. There is no option to insert a value as raw HTML.

Show whether the shop is open. Change `open` to `false` to see **Closed**.

```blasto
fn main() {
    let open = true;
    print(html.template("<p>{% if open %}Open{% else %}Closed{% endif %}</p>"))
}
```

```output
<p>Open</p>
```

The condition must be a boolean. Close each branch’s HTML tags inside that branch. In [the ticket desk](https://github.com/blasto333/blasto/tree/main/examples/browser), `{% if cgi %}` chooses the price address when the page is built. The browser uses the same JavaScript in both cases.

Make one list item for each shop. In [shops.blasto](https://github.com/blasto333/blasto/blob/main/examples/shops.blasto), the line break after `</li>` repeats with each name.

```blasto
fn main() {
    let shops = ["Tea & Cake", "Book Nook"];
    print(html.template("""<ul>
{% for shop in shops %}  <li>{{ shop }}</li>
{% endfor %}</ul>"""))
}
```

```output
<ul>
  <li>Tea &amp; Cake</li>
  <li>Book Nook</li>
</ul>
```

Use the name of a fixed or growable list after `in`. The current item, `shop`, is available inside the loop. Each item counts toward the shared limit of 1,000,000 iterations. Files with template loops have the same AI repair restrictions as files with range loops.

### Put a price in a table

**Source preview after 0.4.0.** This menu has one row. The shop name stays in the first cell, even if it contains an ampersand.

```blasto
fn main() {
    let shop = "Tea & Cake";
    print(html.template("""<table><tr><th scope="row">{{ shop }}</th><td>$2</td></tr></table>"""))
}
```

```output
<table><tr><th scope="row">Tea &amp; Cake</th><td>$2</td></tr></table>
```

### Template limits

- Pair each opening tag with its closing tag. Use `h1` through `h6`, `p`, `ul`, `ol`, `li`, `summary`, `small`, `pre`, `b`, `span`, `div`, `strong`, `section`, `em`, `header`, `footer`, `main`, `article` or `code`. Only `br` and `hr` stand alone.
- For tables, use `table`, `caption`, `thead`, `tbody`, `tfoot`, `tr`, `th` and `td`. On a header cell (`th`), `scope` can be `"row"`, `"col"`, `"rowgroup"` or `"colgroup"`. Blasto checks that tags match. Choose the correct order for the table yourself.
- Use `aria-hidden="true"` to hide a repeated label from screen readers. The only other supported value is `"false"`.
- Use fixed, double-quoted values for `class`, `id`, `title`, `role`, `tabindex` and `aria-label`. Use each attribute at most once per tag. Keep braces and angle brackets out of attribute values. For example, write `<p class="hours">{{ hours }}</p>` inside triple quotes.
- HTML tags, conditions and loops can nest 16 levels deep in total. Each template can use up to 256 markers, counting both `{{ ... }}` and `{% ... %}`.

### Join text and write fixed HTML

Use a helper when several parts of a page need the same layout. Pass the original text each time. `html.template` escapes it once.

```blasto
fn heading(name: str) -> str {
    html.template("<h1>{{ name }}</h1>")
}

fn main() {
    print(heading("Tea & Cake"))
}
```

```output
<h1>Tea &amp; Cake</h1>
```

`text.join` combines a fixed or growable list of strings. Use it when you need to combine complete sections. For quoted attributes outside a template, `html.escape` handles special characters. Check link destinations separately. Keep untrusted values out of scripts, styles and raw markup.

For a section of fixed HTML, use three double quotes at each end. Everything between them is literal text, including spaces, backslashes, quotes and line breaks. Windows line endings become a single newline. There is no interpolation. The closing three quotes end the block. Use ordinary quoted strings with escapes when you need those three characters in the output.

```blasto
fn main() {
    print("""<header>
  <a href="/">Home</a>
</header>""")
}
```

```output
<header>
  <a href="/">Home</a>
</header>
```

[Blasto’s homepage](https://github.com/blasto333/blasto/blob/main/website/home.blasto) uses the same tools. Run `target/release/blasto website/home.blasto` from the checkout to see the complete HTML. The build saves that output as a static page.

### Split text into a list

**Source preview after 0.4.0.** Three names arrive on one line. Split at each comma to get a list of three strings.

```blasto
fn main() {
    let mut names: [str] = text.split("Sam,Lee,Jo", ",");
    print(len(names));
    print(names[0])
}
```

```output
3
Sam
```

Use a nonempty separator. Each match ends one part. Two commas in a row leave an empty part. Splitting an empty string gives one empty part. The [guest list program](https://github.com/blasto333/blasto/blob/main/examples/guests.blasto) trims spaces and skips blank names.

Use `if let` if the separator comes from a person. An empty separator or a result over the [list limits](#growable-list-limits) takes the `else` branch. The plain declaration above stops the calculation in either case.

```blasto
fn main() {
    let separator = "";
    if let names: [str] = text.split("Sam,Lee", separator) {
        print(len(names))
    } else {
        print("Check the list and separator.")
    }
}
```

```output
Check the list and separator.
```

### Other small functions

**Source preview after 0.4.0.** [Look up library functions](https://blasto.dev/docs/#look-up-library-functions) in your copy of the compiler for examples and types.

- `text.bytes("Tea")` returns `3` as an `i64`. A letter can take several UTF-8 bytes. PHP’s `strlen` counts the same bytes.
- `text.chars("Café")` returns `4` as an `i64`. It counts Unicode scalar values. A single visible symbol can contain several of these.
- `text.slice("Café", 2, 2)` returns `"fé"`. Start at position 2, counting from zero, and take up to two characters. It counts the same way as `text.chars`. A start beyond the end gives an empty string. Both numbers must be nonnegative `i64` values.
- `text.replace("Tea and Tea", "Tea", "Milk")` returns `"Milk and Milk"`. It replaces each non-overlapping match from left to right. An empty search leaves the original text unchanged.
- `text.repeat("Hi", 2)` returns `"HiHi"`. The count must be a nonnegative `i64`.
- `text.upper` and `text.lower` change ASCII letters. Other characters keep their original form. They correspond to PHP 8.2+ `strtoupper` and `strtolower`.
- `text.trim` removes spaces, tabs, line feeds, carriage returns, NUL and vertical tabs from both ends, like PHP’s default `trim`.
- `text.contains`, `text.starts_with` and `text.ends_with` each take two strings and return a boolean. Searches are case-sensitive. They correspond to `str_contains`, `str_starts_with` and `str_ends_with`.
- `text.strip_prefix("Café au lait", "Café ")` returns `"au lait"`. It removes one exact match at the start.
- `text.strip_suffix("menu.txt.txt", ".txt")` returns `"menu.txt"`. It removes one exact match at the end. Both functions keep the original text if the match is missing or the second string is empty.
- `math.clamp(12, 0, 10)` returns `10`. It keeps the value between the two limits, inclusive. All three numbers are `i64`. Putting the higher limit first stops the calculation.
- `math.min` and `math.max` compare two `i64` numbers. `math.abs` takes one `i64`. The most negative number has no positive `i64` counterpart and causes an overflow. Use the [PHP importer](https://blasto.dev/docs/migration.md) only when these limits fit your data.

The result of `json.encode`, `text.join`, `text.slice`, `text.repeat`, `text.replace`, `html.escape` or `html.template` may contain up to 1 MiB of UTF-8 text per call. Exceeding that limit stops the calculation. This does not limit total program memory.

A dotted call like `cart.total(2)` selects a built-in function or a helper in the same file. A field like `tea.price` reads a value without calling a function. Neither form loads arbitrary Rust packages, fetches software or grants file or network access.

## Compact grammar

[Core syntax v1](https://github.com/blasto333/blasto/tree/main/verification/syntax) protects six working programs and six expected errors. A preview can change before it joins that set. The [downloadable grammar](https://blasto.dev/docs/blasto.ebnf) includes the source experiments after 0.4.0. It uses EBNF with one rule per line and indented alternatives. Quoted tokens are literal. Brackets mark optional parts and braces mark repetition. Only `main` can use `print` and `fail`, including in its nested blocks. Use `break` and `continue` only inside a loop.

```text
file    = { record | main | helper | test }
record  = "record" record_name "{" param { "," param } "}"
record_name = uppercase { letter | digit | "_" }
name    = (letter | "_") { letter | digit | "_" }
letter  = uppercase | ? ASCII lowercase letter ?
uppercase = ? ASCII uppercase letter ?
digit   = ? ASCII decimal digit ?
decimal = digit { digit }
string  = ? quoted or block string ?
path    = ? quoted GET path ?
create  = record_name "(" field { "," field } ")"
field   = name ":" expr
main    = "fn" "main" "(" [ input { "," input } ] ")" block
input   = param | "@stdin" name ":" "str"
route   = "@GET" path [ "(" name "<=" decimal ")" ] [ "->" name ]
helper  = signature "{" { statement } expr "}"
signature = "fn" helper_name "(" [ param { "," param } ] ")" "->" type
          | "fn" helper_name "(" [ pure_param { "," pure_param } ] ")" "->" pure_type "!" "pure"
          | route "fn" name "(" [ query { "," query } ] ")" "->" (query_type | "str") "!" "pure"
helper_name = name [ "." name ]
param   = name ":" type
type    = integer_type | "str" | "bool"
pure_param = name ":" (pure_type | "[" pure_type "]")
pure_type = type | record_name
query   = name ":" query_type
query_type = "u8" | "u16" | "u32"
block   = "{" { statement | print ";" } [ print | fail ] "}"
fail    = "fail" "(" string ")" [ ";" ]
statement = binding | assign | list_change | branch | loop | ("break" | "continue") ";"
list_change = update ";"
update  = name "." ("push" | "remove") "(" expr ")"
        | name "." "set" "(" expr "," expr ")"
branch  = "if" expr block [ "else" (branch | block) ]
        | "if" guard block { "else" "if" (expr | guard) block } "else" block
        | "if" { (expr | guard) block "else" "if" } json_guard block "else" limit_name block
guard   = guarded_read | "try" update
guarded_read = json_guard | list_guard split_read
             | "let" name "=" (name "[" expr "]" | conversion "(" expr ")")
list_guard = "let" [ "mut" ] name ":" "[" (type | record_name) "]" "="
json_guard = list_guard json_read
limit_name = "(" name ")"
integer_type = "u8" | "u16" | "u32" | "u64" | "i8" | "i16" | "i32" | "i64"
conversion = integer_type | "checked_u8" | "checked_u16" | "checked_u32" | "checked_u64"
           | "checked_i8" | "checked_i16" | "checked_i32" | "checked_i64"
loop    = "for" name "in" expr [ range_op expr ] block | "while" expr block
range_op = "..=" | ".."
assign  = name "=" expr ";"
binding = "let" [ "mut" ] name [ ":" type ] "=" expr ";"
        | "let" "mut" name ":" "[" (type | record_name) "]" "=" list_start ";"
list_start = "[" "]" | list_read
list_read = json_read | split_read
json_read = "json.decode" "(" expr ")"
split_read = "text.split" "(" expr "," expr ")"
print   = "print" "(" expr { "," expr } ")"
test    = "test" side "==" side [ ";" ] | range_test
range_test = "test" "for" name "in" decimal range_op decimal "{"
             helper_name "(" value { "," value } ")" "==" value [ ";" ] "}" [ ";" ]
value   = name | decimal | "true" | "false" | quoted_text
quoted_text = ? ordinary double-quoted string ?
side    = side_and { "||" side_and }
side_and = side_cmp { "&&" side_cmp }
side_cmp = sum [ other sum ]
expr    = and { "||" and }
and     = compare { "&&" compare }
compare = sum [ ("==" | other) sum ]
other   = "!=" | "<=" | ">=" | "<" | ">"
sum     = product { ("+" | "-") product }
product = atom { ("*" | "/" | "%") atom }
atom    = ("-" | "!") atom | primary [ "[" expr "]" ]
list    = "[" expr { "," expr } "]"
primary = decimal | string | "true" | "false" | name | list | "(" expr ")"
        | create | name "." name
        | "if" (expr | guarded_read) "{" expr "}" "else" "{" expr "}"
        | "if" json_guard "{" expr "}" "else" limit_name "{" expr "}"
        | helper_name "(" [ expr { "," expr } ] ")" | conversion "(" expr ")"
```

The grammar describes structure. The compiler also checks types, scope and limits. A name in a range test value must be the loop variable. Each file must contain exactly one `main`. A helper can read a list parameter only when marked `!pure`. A call to `text.split` or `json.decode` needs a typed list binding.

## Diagnostics and limits

Read the exit status and JSON from `check`. Success returns `{"ok":true}`. For `parse` errors inspect the one-based line and column. A `compile` error can point to the start of a statement or declaration, with a null column. Generated Rust names prefix plain helpers with `f_` and locals with `v_`.

The parser limits each expression to 256 atoms and 64 nesting levels. Split complex expressions with `let`. Use checked conversions for numbers and `print` for output. The argument to `html.template` must be a string literal. Only this function fills in placeholders. Only the [generation command](https://blasto.dev/docs/generation.md) accepts a missing `?body` expression. This subset has no floats, import statements or package calls.
