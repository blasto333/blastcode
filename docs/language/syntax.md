# Blasto syntax

Three bags hold two apples each. Save the example as `main.blasto`. Use [Blasto 0.5.0](README.md) from the repository root and run `target/release/blasto main.blasto`.

```blasto
function apples(bags: u32, per_bag: u32): u32 {
    return bags * per_bag;
}

function main(): void {
    const count = apples(3, 2);
    console.log(count);
}
```

```output
6
```

`function` defines a function. The two inputs and the result after `):` are `u32`, a type for whole numbers starting at zero. `const` gives the result a name. `main` runs first.

Save each example separately. Blasto 0.5.0 accepts only TypeScript-style syntax. The 0.4.0 compiler uses earlier syntax and cannot run these examples. For examples marked **Source preview**, build the current checkout with `cargo build --release --locked`. Blasto checks the source and produces safe Rust for native and WebAssembly builds. It never runs your file as JavaScript.

## Declarations and statements

- Write one `main` function in the UTF-8 `.blasto` file you run. With no inputs, write `function main(): void { console.log("Hello"); }`. A `void` function returns no value.
- Start with `const count = 3;`. Blasto infers a type. Use `let` for values that change. End declarations, calls, assignments and returns with a semicolon.
- `console.log(count);` writes the value and a newline. Use a separate call for each output line.
- Declare helpers in any order. Give each parameter a unique name and a type. Pass arguments in order.
- Write `return count;` to give a value back. You can return early in a branch. Helpers cannot call `main`. Use a helper with a typed result to keep calculations separate from printing.

## Share a public calculation

**Source preview.** Two people arrive for a class of five. The page and the server can use the same function to show three seats left. Build the compiler with `cargo build --release --locked` and use `target/release/blasto`. Released 0.5.0 lacks `export`.

```blasto
@GET("/seats", "left", guests <= 5)
export function remaining(guests: u32): u32 {
    return capacity() - guests;
}
export function capacity(): u32 { return 5; }
test(remaining(2) === 3);
function main(): void { console.log(remaining(2)); }
```

```output
3
```

- Put `export` before `function` and after any `@GET` annotation. A route alone makes an HTTP endpoint. Add `export` only when people may inspect the calculation on their device.
- To [limit a GET input](web.md#limit-a-get-input), use `@GET("/price", "price", item >= 1 && item <= 3)`. The route and browser entry accept 1 through 3. Calls within Blasto still use the parameter type alone.
- A public helper can use built-ins and other public helpers. Mark each one, including `capacity` above. If it uses a record, mark the type with `export interface` too. This includes objects whose type Blasto infers. The compiler checks these rules even on the command line.
- Keep `main`, printing and other `void` functions private. Keep permission checks and sensitive data on the server. Review all public code and strings before sharing.
- [Choose one browser entry](cli.md#choose-a-browser-function) with a plain name and simple inputs and result. A helper it calls can have a dotted name or work with records.

## Import a local calculation

**Source preview.** Three bags of apples at 125 cents each cost 375 cents. The [market program](https://github.com/blastoinc/blasto/blob/main/examples/market/main.blasto) keeps the price per bag in `main.blasto`. It shares the calculation in [prices.blasto](https://github.com/blastoinc/blasto/blob/main/examples/market/prices.blasto) so another program can use it too.

Start `main.blasto` with `import { Order, subtotal } from "./prices.blasto";`. In `prices.blasto`, `export interface Order` describes the purchase and `export function subtotal` calculates the cost. The market program builds an `Order` and calls `subtotal(order)`.

Released Blasto 0.5.0 lacks local imports. From the repository root, build the preview and run the entry file.

```sh
cargo build --release --locked
target/release/blasto check examples/market/main.blasto
target/release/blasto test examples/market/main.blasto
target/release/blasto run examples/market/main.blasto -- 3
```

The last command prints `375`. The route `GET /apples?bags=3` returns `{"cents":375}`. It accepts 1 through 6 bags.

[A second command](https://github.com/blastoinc/blasto/tree/main/examples/market#add-up-saved-orders) reads one order per line and imports the same `Order` and `subtotal`. Three bags at 125 cents each and two at 50 cents each add up to `475`. The command prints a total only after checking every nonblank line.

- Keep `main`, tests, routes and `void` functions in the entry file. A library can contain imports, interfaces and functions that return values. Blasto checks every file it loads.
- Put imports before declarations. In each file, import each name you need once, directly from the file that exports it. Include interfaces used in parameter and return types and any that Blasto infers from objects. Use plain names for local imports. The source preview lets you rename a standard library function with `as`, as in `import { get as envGet } from "blasto:env";`. Only a `rust:` path accepts `* as name`. An optional comma can follow the last name.
- In the source preview, use a `blasto:` path such as `"blasto:http"` to import from the [standard library](stdlib.md). These modules come with the compiler. They need no extra file and do not count toward the file limit.
- In the source preview, use a `rust:` path such as `"rust:slug@0.1"` to import from a Rust crate. See [Use Rust with Blasto](rust-interop.md).
- In the source preview, use a `pkg:` path such as `"pkg:acme/prices@v1"` to import named exports from an external `.blasto` package. See [Import a package](packages.md). `blasto:` stays reserved for modules that come with the compiler.
- Give each helper and interface a unique name across the program, even for private declarations. Two files can import the same library. An import chain cannot lead back to a file already in that chain.
- Use a double-quoted path such as `"./shop/prices.blasto"`. Start from the importing file's folder and stay there or in a subfolder. Use ASCII letters, digits, `_` and `-` in folder names and in the name before `.blasto`. Match the spelling and case exactly. Avoid reserved device names. Parent paths, symbolic links and web addresses are unsupported.
- A program with imports can have up to 32 files including the entry file. Together they can use up to 1 MiB of UTF-8 text, counting a newline between files.

Use the entry file for `doc`, `build`, `serve` and the Worker check with `doctor`. Try `target/release/blasto map examples/market --find subtotal --json` to locate the calculation. Keep prompt generation, automated repairs and live hotfixes to single-file programs.

## Give a local value a type

Two tickets at $4 each cost $8. The ticket count is a whole number. Blasto can work out the type of the total from the calculation.

```blasto
function main(): void {
    const tickets: u32 = 2;
    const total = tickets * 4;
    console.log("Total $", total);
}
```

```output
Total $8
```

Start with `const`. Add `: type` to check a particular type. Use `let tickets: u32 = 2;` if the count can change. Use `string` for text and `boolean` for true or false. To turn text such as `"2"` into a number, use [a checked conversion](#read-a-number-from-text).

## Print a label and a number

Print a bus stop sign. The number can stay a number.

```blasto
function main(): void {
    const stop = 7;
    console.log("Stop ", stop, " is open");
}
```

```output
Stop 7 is open
```

Separate the pieces with commas. Blasto prints them from left to right and adds one newline at the end. It adds no spaces. Keep spaces in the quoted text.

Use 1 to 64 pieces of text, whole numbers or booleans. Leave off the final comma. Combine two strings with `"Hi " + name` or several with `parts.join("")`. Use `label += name;` to add text to a string declared with `let`. Adding a number to a string is a type error. Use a template string to include a number in text.

## Build a label with a template string

Remove spaces from a guest name and put the name on a badge. A pair of backticks lets you insert a value with `${...}`.

```blasto
function main(): void {
    const name = "  Sam  ";
    console.log(`Welcome, ${name.trim()}!`);
}
```

```output
Welcome, Sam!
```

Use this for ordinary text. To include data in HTML, use [HTML templates](#html-templates) so special characters are escaped.

## Add up a list of prices

Three items cost $4, $5 and $6. Add each price to a running total. The result is $15.

```blasto
function main(): void {
    const prices = [4, 5, 6];
    let total = 0;
    for (let i = 0; i < prices.length; i++) {
        total = total + prices[i];
    }
    console.log(total);
}
```

```output
15
```

- `prices[0]` is the first price, 4. `prices.length` is the number of prices, 3.
- `i` starts at 0. `i++` moves to the next position. The loop visits 0, 1 and 2.
- `let` lets the total change. It goes from 0 to 4, then 9, then 15. Add another price inside the brackets and the same loop picks it up.

### Check each price

How many menu items cost $5 or less? The $4 and $5 items qualify, so [this example](https://github.com/blastoinc/blasto/blob/main/examples/affordable.blasto) prints `2`.

```blasto
/// Count menu items that cost at most the given amount.
/// test(affordable(5) === 2);
function affordable(limit: u32): u32 {
    const prices = [4, 5, 6];
    let count = 0;
    for (const price of prices) {
        if (price <= limit) {
            count = count + 1;
        }
    }
    return count;
}

test(affordable(3) === 0);
test(affordable(6) === 3);

function main(): void {
    console.log(affordable(5));
}
```

```output
2
```

- `for (const price of prices)` gives you each price in order. You can also write `for (const price of [4, 5, 6])`. Use a [counted loop](https://github.com/blastoinc/blasto/blob/main/examples/order.blasto) when you need the positions.
- Use parentheses for the condition. Braces group statements. In `main`, `for (let seat = 1; seat < 4; seat++) { console.log(seat); }` prints 1, 2 and 3 on separate lines.
- The `if` block adds one to the count only when the price is within your limit. A block can contain several statements. Use `else if` to try another condition and `else` for everything left over. Both are optional here.
- Leave off the semicolon after a block. A single statement such as `if (ready) return 1;` can omit braces. Use braces for declarations and for multiple statements.

### Repeat while a condition is true

Count down from three. When the count reaches zero, print `Go!`.

```blasto
function main(): void {
    let seconds = 3;
    while (seconds > 0) {
        console.log(seconds);
        seconds = seconds - 1;
    }
    console.log("Go!");
}
```

```output
3
2
1
Go!
```

A `while` loop checks its condition before each turn. Start at zero and you see only `Go!`. Both plain `if` and `while` require a boolean.

Inside a `for` or `while` loop, `continue;` skips to the next turn and `break;` ends the nearest loop. For example, `if (price > limit) { continue; }` skips a price you cannot afford.

### Filter, change and total items

A shop sells three snacks for $4, $5 and $6. Buy two of each snack that costs $5 or less. The two $4 snacks cost $8 and the two $5 snacks cost $10. Together they cost $18.

```blasto
function main(): void {
    const prices: u32[] = [4, 5, 6];
    const affordable = prices.filter(price => price <= 5);
    const pairs = affordable.map(price => price * 2);
    const total = pairs.reduce((sum, cost) => sum + cost, 0);
    console.log(total);
}
```

```output
18
```

`filter` keeps selected items, `map` produces a value for each one, and `reduce` combines the results starting at zero. The word before `=>` names the current item. The first argument to the `reduce` function holds the running total.

### Check some or all prices

**Source preview after 0.5.0.** Can you buy a snack for $3 or less? Yes, the apple costs $2. Does every snack fit your budget? No, the toast costs $4.

```blasto
function main(): void {
    const prices = [4, 2];
    console.log(prices.some(price => price <= 3));
    console.log(prices.every(price => price <= 3));
}
```

```output
true
false
```

- `some` stops at the first match and returns `true`. An empty list has no match, so it returns `false`.
- `every` stops at the first item that fails the check and returns `false`. On an empty list, nothing fails, so it returns `true`.

### Find a snack within budget

**Source preview after 0.5.0.** With $3, [this program](https://github.com/blastoinc/blasto/blob/main/examples/pick-snack.blasto) picks the apple. With $1, it prints `No match`. If you have $4, both snacks qualify and the toast comes first.

```blasto
interface Snack { name: string; price: u32; }

/// Pick the first snack we can afford.
function pickSnack(budget: u32): string {
    const toast: Snack = { name: "Toast", price: 4 };
    const apple: Snack = { name: "Apple", price: 2 };
    const menu = [toast, apple];
    if (const snack = menu.find(item => item.price <= budget)) {
        return snack.name;
    } else {
        return "No match";
    }
}

test(pickSnack(4) === "Toast");
test(pickSnack(2) === "Apple");
test(pickSnack(1) === "No match");

function main(): void {
    console.log(pickSnack(3));
    console.log(pickSnack(1));
}
```

```output
Apple
No match
```

`find` stops at the first match. Use the match inside the `if` block and handle a missing match in `else`.

For a one-line choice, write `const guest = names.find(name => name.startsWith("J")) ?? "Guest";`. Blasto uses the fallback only when nothing matches. A matching `0`, `false` or empty string still counts. The fallback must have the same type as an item. A plain `.find(...)` without either choice is an error. Blasto never fills in `null` or guesses a value.

Both forms of `find` also work on a list you write directly or get from another method. To trim names before searching, use `names.map(name => name.trim()).find(name => name.startsWith("J")) ?? "Guest"`.

You can also guard a position or a character at the end of a chain, as in `if (const initial = name.trim().charAt(0))`. The `else` handles only the last lookup. In `names[0].charAt(0)`, a missing name still stops the program. If the list can be empty, check `names[0]` separately first.

`some`, `every` and `find` work on lists of integers, strings, booleans or records. As with `filter`, use an arrow or a [named helper](#reuse-a-helper-on-a-list) that takes one item and returns a boolean.

### Fixed lists

A fixed list such as `const prices = [4, 5, 6];` holds 1 to 64 values of the same type. A file can use up to 1,024 items across all fixed list literals. Use a fixed list when the items stay the same. For a list that starts empty, see **Grow a shopping list** below.

To choose between two fixed lists, give each list a name first. For example, use `const small = [1]; const large = [2, 3];` and then `total(ready ? large : small)`.

Positions and lengths use `u32`. To handle missing items explicitly, use `if (const name = menu[i]) { return name; } else { return "Unavailable"; }`. A plain `menu[i]` stops the calculation if the position is missing, even with `--release`. See the [menu example](https://github.com/blastoinc/blasto/blob/main/examples/lists.blasto).

### Pick a box

The first box holds 12 apples and the second holds 8. Positions start at zero, so use slot 1 for the second box.

```blasto
function pick(slot: u32): u32 {
    const boxes: u32[] = [12, 8];
    return boxes[slot];
}

function main(): void {
    console.log("Apples ", pick(1));
}
```

```output
Apples 8
```

**Source preview after 0.5.0.** Try `pick(2)`. There is no third box. Native and WASI command-line programs report `list index out of bounds in pick at line 3, column 17`. The column points to the opening `[` in `boxes[slot]`. If a missing box should count as zero, use `return boxes[slot] ?? 0;`. To tell a missing box from an empty one, use `if (const count = boxes[slot])` with an `else` branch.

### Read a letter from a label

The first box says Apple. Its last letter is `e`. Count from zero for both the box and the letter.

```blasto
function letter(slot: u32, position: u32): string {
    const names: string[] = ["Apple", "Café"];
    return names[slot].charAt(position);
}

function main(): void {
    console.log(letter(0, 4));
    console.log(letter(1, 3));
}
```

```output
e
é
```

**Source preview after 0.5.0.** Try `letter(0, 5)`. Native and WASI command-line programs report `string index out of bounds in letter at line 3, column 24`. That points to the `c` in `charAt`. To show a question mark for a missing letter, use `return names[slot].charAt(position) ?? "?";`. A missing box still stops at `[` on the same line. Check the box first if it might be missing.

### Shorten a label

The last two letters of Café are `fé`. Start at position 2, counting from zero, and keep two letters.

```blasto
function shorten(name: string, start: i64, count: i64): string {
    return name.substr(start, count);
}

function main(): void {
    console.log(shorten("Café", 2, 2));
}
```

```output
fé
```

**Source preview after 0.5.0.** Try `shorten("Café", 2, -1)`. Native and WASI command-line programs report `substr needs a nonnegative start and count in shorten at line 2, column 17`. That points to the `s` in `substr`. A count of zero gives an empty result. To count back from the end, `"Café".slice(-2, 4)` returns `"fé"`.

### Label the boxes

Print one apple for each box. Two boxes need two apples.

```blasto
function label(boxes: i64): string {
    return "🍎".repeat(boxes);
}

function main(): void {
    console.log(label(2));
}
```

```output
🍎🍎
```

**Source preview after 0.5.0.** Try `label(-1)`. Native and WASI command-line programs report `repeat needs a nonnegative count in label at line 2, column 16`. That points to the `r` in `repeat`. Zero boxes give an empty string. The result must fit in 1 MiB of UTF-8 text.

### Count fruit names

A comma separates Apple from Pear. Split the text at the comma and count the two names.

```blasto
function countNames(separator: string): u32 {
    return "Apple,Pear".split(separator).length;
}

function main(): void {
    console.log(countNames(","));
}
```

```output
2
```

**Source preview after 0.5.0.** Try `countNames("")`. Native and WASI command-line programs report `split needs a nonempty separator in countNames at line 2, column 25`. That points to the `s` in `split`.

A list can hold 1,024 parts, including empty ones. If the text has too many parts, `list limit exceeded (1024 items)` also points to `split`. [Use a fallback](#split-text-into-a-list) to ask for a shorter list or a different separator.

### Add a fruit name

Add Plum to Apple and Pear. The list now has three names.

```blasto
function addPlum(saved: string): u32 {
    let names: string[] = saved.split(",");
    names.push("Plum");
    return names.length;
}

function main(): void {
    console.log(addPlum("Apple,Pear"));
}
```

```output
3
```

**Source preview after 0.5.0.** If the list already has 1,024 names, native and WASI command-line programs report `list limit exceeded (1024 items) in addPlum at line 3, column 11`. The column points to the `p` in `push`. Adding too much text also points there.

When the list might be full, use [`if (names.tryPush("Plum"))`](#keep-the-list-after-a-failed-edit) with an `else` block. If the new name won't fit, the list stays unchanged.

### Replace a fruit name

Change Pear to Plum. Count from zero, so Apple is in slot 0 and Pear is in slot 1.

```blasto
function replaceFruit(slot: u32): string {
    let names: string[] = ["Apple", "Pear"];
    names.set(slot, "Plum");
    return names.join(", ");
}

function main(): void {
    console.log(replaceFruit(1));
}
```

```output
Apple, Plum
```

**Source preview after 0.5.0.** Try `replaceFruit(2)`. There is no third name. Native and WASI command-line programs report `list index out of bounds in replaceFruit at line 3, column 11`. The column points to the `s` in `set`. A replacement that takes the list over its 1 MiB text limit also points there.

If the slot might be missing or the name too long, use [`if (names.trySet(slot, "Plum"))`](#keep-the-list-after-a-failed-edit) with an `else` block. If the replacement fails, the list keeps both original names.

### Change a fruit name by slot

You can also write `names[slot] = "Plum";` to replace a name. Slot 1 changes Pear to Plum and leaves Apple in place.

```blasto
function renameFruit(slot: u32): string {
    let names: string[] = ["Apple", "Pear"];
    names[slot] = "Plum";
    return names.join(", ");
}

function main(): void {
    console.log(renameFruit(1));
}
```

```output
Apple, Plum
```

**Source preview after 0.5.0.** Try `renameFruit(2)`. There is no third name. Native and WASI command-line programs report `list index out of bounds in renameFruit at line 3, column 10`. The column points to the opening `[`. A replacement that takes the list over its 1 MiB text limit also points there. If the change might fail, use [`trySet`](#keep-the-list-after-a-failed-edit) to keep the original list.

### Remove a fruit name

Remove Pear from slot 1. Only Apple remains.

```blasto
function removeFruit(slot: u32): string {
    let names: string[] = ["Apple", "Pear"];
    names.remove(slot);
    return names.join(", ");
}

function main(): void {
    console.log(removeFruit(1));
}
```

```output
Apple
```

**Source preview after 0.5.0.** Try `removeFruit(2)`. There is no third name. Native and WASI command-line programs report `list index out of bounds in removeFruit at line 3, column 11`. The column points to the `r` in `remove`.

When a name might already be gone, use [`if (names.tryRemove(slot))`](#keep-the-list-after-a-failed-edit) with an `else` block. If the slot is missing, the list stays unchanged.

### Join fruit names

Print the names on one line. `join(", ")` puts a comma and a space between each pair of names.

```blasto
function fruitLabel(names: string[]): string {
    return names.join(", ");
}

function main(): void {
    console.log(fruitLabel(["Apple", "Pear"]));
}
```

```output
Apple, Pear
```

**Source preview after 0.5.0.** The names and separators together must fit in 1 MiB of UTF-8 text. If the label is too long, native and WASI command-line programs report `text result exceeds 1 MiB in fruitLabel at line 2, column 18`. The column points to the `j` in `join`.

### Pass a list to a function

A $4 sandwich, a $3 drink and a $2 cookie cost $9. Use [the same function](https://github.com/blastoinc/blasto/blob/main/examples/prices.blasto) for a different order by changing the list.

```blasto
/// Add the prices in any order.
function total(prices: u32[]): u32 {
    let sum = 0;
    for (const price of prices) {
        sum = sum + price;
    }
    return sum;
}

test(total([4, 3, 2]) === 9);
test(total([5, 3]) === 8);

function main(): void {
    console.log(total([4, 3, 2]));
}
```

```output
9
```

- `prices: u32[]` means the function can read a list of whole numbers. It works with a fixed list, a growable list or values written directly in the call. The second test checks an order with just two items.
- Blasto passes a read-only view. The call does not copy the whole list. After the call, the original owner can still add, change or remove items in a growable list.
- You can pass a list of strings, booleans or records. Write tests directly in the file. Automatic expression repair skips files with list parameters.
- A helper can read a list internally even when your program starts in `main`, a web route or a JavaScript call. Those entry points still take individual values.

### Read the last shopping item

**Source preview after 0.5.0.** Tea is last on the shopping list. For an empty list, show `Empty`.

```blasto
function last(names: string[]): string {
    return names.at(-1) ?? "Empty";
}
test(last(["Tea"]) === "Tea");
test(last([""]) === "");
function main(): void {
    const empty: string[] = [];
    console.log(last(["Milk", "Bread", "Tea"]));
    console.log(last(empty));
}
```

```output
Tea
Empty
```

- Give `.at()` one `i64` position. Count from zero at the start, or use `-1` for the last item and `-2` for the one before it. On this list, `names.at(1) ?? "Empty"` and `names.at(-2) ?? "Empty"` both give Bread.
- Use `??` to choose a fallback of the same type. It runs only for a missing position. Zero, `false` and an empty string all count as items. To take separate actions, use `if (const item = names.at(-1))` with an `else` branch. Blasto requires one of these choices.
- Ordinary list indexes and list slices still use `u32`. For a character in a string, use `.charAt()`.

What if you replace `names.at(-1)` on line 2 with `names[names.length - 1]`? The full list still gives `Tea`. For the empty list, subtracting one from zero stops the program before `??` can choose a fallback. The native and WASI programs report `subtraction overflow in last at line 2, column 31`. That column points to the minus sign. Use `.at(-1)` to handle both lists.

### Preview a shopping list

**Source preview after 0.5.0.** Show the first two items, Milk and Bread. The full shopping list still has three items.

```blasto
function preview(names: string[]): string {
    return names.slice(0, 2).join(", ");
}
test(preview(["Milk", "Bread", "Tea"]) === "Milk, Bread");
test(preview(["Milk"]) === "Milk");
function main(): void {
    const names = ["Milk", "Bread", "Tea"];
    console.log(preview(names));
    console.log(names.length);
}
```

```output
Milk, Bread
3
```

- `names.slice(start, end)` copies items in order. Count from zero and stop before `end`. Use two `u32` positions. To skip Milk and show Bread, write `names.slice(1, 2)`.
- A position past the end stops at the list length. An empty list, equal positions or an end before the start gives an empty list. Check for a missing item when you read a position, as in `names.slice(0, 2)[0] ?? "Empty"`.
- You can copy numbers, strings, booleans or records. Changing the original list leaves the copy alone. Each copied item counts toward the loop limit. The usual [list limits](#growable-list-limits) apply to the copy.
- When one choice is a slice, you can write the other list directly, as in `const picked = ready ? names.slice(0, 1) : ["Tea"];`. You can also use a list from `.map()`. Only the selected side runs.
- On a string, `.slice()` takes two `i64` positions. A negative position counts back from the end of the text. To [read the last item of a list](#read-the-last-shopping-item), use `names.at(-1) ?? "Empty"`.

### Reuse a helper on a list

Print `Jo, Lee` on a guest list. [This example](https://github.com/blastoinc/blasto/blob/main/examples/guest-names.blasto) trims extra spaces and skips a blank entry. Passing a helper by name is a **source preview after 0.5.0**.

```blasto
/// Remove spaces around a guest's name.
function cleanName(name: string): string {
    return name.trim();
}

/// Skip blank entries.
function hasName(name: string): boolean {
    return name !== "";
}

test(cleanName(" Jo ") === "Jo");
test(hasName("") === false);

function main(): void {
    const guests = [" Jo ", "  ", "Lee"];
    const names = guests.map(cleanName).filter(hasName);
    console.log(names.join(", "));
}
```

```output
Jo, Lee
```

Write `.map(cleanName)` without calling `cleanName` yourself. Blasto calls it once per item. Then `.filter(hasName)` keeps each name for which `hasName` returns `true`. You can test each helper on its own.

For a total, use a [namespaced helper](#group-helpers-with-namespaces) such as `function cart.add(total: u32, price: u32): u32 { return total + price; }`. With `prices.reduce(cart.add, 0)`, Blasto starts at zero and passes the running total first, then the next price. The helper returns the same type as the starting value.

Blasto looks up the helper at compile time. Use a function defined in this file or [import a public function by name](#import-a-local-calculation). Keep local names distinct from the function and its namespace. For a built-in like `Math.abs`, use an arrow such as `numbers.map(n => Math.abs(n))` on a list of `i64` values.

### Process list items in parallel

**Native source preview after 0.5.0.** If each item takes a lot of work, you can split the list across CPU workers. For example, `[2, 3, 5].parallelMap(n => n * 2, 2)` produces `[4, 6, 10]` in that order. Use ordinary `.map()` for a small job like this. Starting threads takes time.

Use an arrow or a named helper that returns a value. A call such as `list.parallelMap(2, 3)` still calls a helper in the `list` namespace because a number cannot be a callback. The second argument must be a number written directly from 2 to 8. Blasto starts at most that many workers, one per item for shorter lists and none for an empty list. The caller waits for them. If a calculation fails, the whole call fails.

Use a native command-line build without `--target`. For WebAssembly, CGI and HTTP servers, use `.map()`. For concurrent requests see [server threads](web.md#run-requests-in-parallel). Parallel calls cannot run inside another parallel callback. All workers share the usual loop budget. Each program run or individual test can start up to 1,024 workers in total.

### Include the last number

Print seat numbers 1 through 3. The equals sign in `seat <= 3` includes the last seat.

```blasto
function main(): void {
    for (let seat = 1; seat <= 3; seat++) {
        console.log(seat);
    }
}
```

```output
1
2
3
```

Run `target/release/blasto examples/seat-numbers.blasto`. Change the condition to `seat < 3` in a copy and it prints only 1 and 2.

### Counting and assignments

- `for (const item of items)` visits the items in order. Use `for (let item of items)` to change a local copy. To change the array itself, use an index outside that loop.
- `for (let i: u32 = 0; i < items.length; i++)` starts at zero and checks the condition before each turn. The update runs after each turn, including a `continue;`. A `break;` or `return` skips it. You can omit `: u32` when the type is clear.
- End assignments with `;` and keep the same type. Use `let` for a value you will change. `total += price;` adds a price to the total. A name declared in a loop or branch stays inside it.
- Change a number with `+=`, `-=`, `*=`, `/=` or `%=`. Both `n++;` and `++n;` add one. Both `n--;` and `--n;` subtract one. Use them as statements or loop updates. All these operations check for overflow.

### Loop limits

- Each run, test or web request gets 1,000,000 iterations across loops and helper calls. A counted loop or `while` uses one iteration each time its condition is true. Exceeding the limit stops the calculation. A web handler returns HTTP 500.
- Like `map`, the source preview methods `some`, `every`, `find` and `findLast` count the full list length toward this limit, even when the search stops early.
- You can nest statement blocks 32 levels deep, including up to 16 loops. Each `else if` counts as another level.
- Files with loops or mutable locals support tests and coverage. The current `fix`, `replay`, `generate` and live hotfix commands reject them.

## Keep a name and price together with records

Tea costs $4 and soup costs $5. [This lunch order](https://github.com/blastoinc/blasto/blob/main/examples/products.blasto) prints `9`. An **interface** describes a record. Each product keeps a name and a price together.

```blasto
interface Product { name: string; price: u32; }

/// Add the prices of tea and soup.
/// test(lunch(5) === 9);
function lunch(soup_price: u32): u32 {
    const tea: Product = { name: "Tea", price: 4 };
    const soup: Product = { name: "Soup", price: soup_price };
    let total = 0;
    for (const item of [tea, soup]) {
        total = total + item.price;
    }
    return total;
}

test(lunch(3) === 7);
test(lunch(5) === 9);

function main(): void {
    console.log(lunch(5));
}
```

```output
9
```

- `Product` describes the two fields. Give each field a value exactly once, in either order. Read `tea.name` to get `"Tea"` or `tea.price` to get `4`.
- If you write `prcie`, `check` can suggest `price` when it is the only close match you have yet to use. For a repeated field, remove the extra name and value. For missing fields, replace the example values in the message with your own.
- You can loop over a fixed or growable list of products. Use a plain variable before the dot. To read the first price in a list called `menu`, write `const first = menu[0];` and then use `first.price`.
- For HTML, give the field a local name first. Write `const label = tea.name;` and use `html.template("<p>{{ label }}</p>")`.

### Find the latest price

**Source preview.** Tea used to cost 200 cents. Now it is free. The list has no price for coffee. Build with `cargo build --release --locked` and use `target/release/blasto`. Released 0.5.0 lacks `findLast`.

```blasto
interface Price { item: string; cents: u32; }

/// Find the latest price in a list ordered from oldest to newest.
function latest(item: string): string {
    const first: Price = { item: "Tea", cents: 200 };
    const sale: Price = { item: "Tea", cents: 0 };
    const prices = [first, sale];
    if (const price = prices.findLast(row => row.item === item)) {
        return `${price.cents} cents`;
    } else {
        return "No price";
    }
}

test(latest("Tea") === "0 cents");
test(latest("Coffee") === "No price");

function main(): void {
    console.log(latest("Tea"));
    console.log(latest("Coffee"));
}
```

```output
0 cents
No price
```

- `findLast` starts at the end of the list. Use an arrow or a [named helper](#reuse-a-helper-on-a-list) that takes one item and returns a boolean. The search stops as soon as the check returns `true`.
- Use an `if` binding with `else` to handle an empty list or a search with no match. Zero, `false` and empty text all count as values.
- After `find` or `findLast`, Blasto points to `?.` if you try optional chaining. Read `price.cents` inside the `if` block as shown above. Using zero for a missing price would make coffee look free.
- To read the first entry by position, use `if (const price = prices[0])`. Read `price.cents` inside the block and handle an empty list in `else`. The source build points to `?.` in `prices[0]?.cents`. A plain `prices[0].cents` stops the calculation if the list is empty.
- For a fallback of the same type, write `[4, 0, 6].findLast(price => price <= 5) ?? 5`. The answer is `0`. Blasto evaluates the fallback only when nothing matches.
- You can search a list returned by another method, as in `names.map(n => n.trim()).findLast(n => n.startsWith("J")) ?? "Guest"`. The fallback covers only the final search. An error in an earlier step still stops the calculation.

### Pass a record to a helper

[This menu](https://github.com/blastoinc/blasto/blob/main/examples/tea.blasto) prints `Tea` and its price, `4`. One helper makes a product. The other reads its price.

```blasto
interface Product { name: string; price: u32; }

/// Make one menu item.
function tea(): Product {
    return { name: "Tea", price: 4 };
}

/// Read the price of any menu item.
function price(item: Product): u32 {
    return item.price;
}

test(price(tea()) === 4);

function main(): void {
    const drink = tea();
    console.log(drink.name);
    console.log(price(drink));
}
```

```output
Tea
4
```

- `function tea(): Product` returns the whole product. Give it a name with `const drink = tea();` before reading `drink.name`.
- `item: Product` means `price` takes a product. The original stays unchanged. When you write `price(drink)`, the function reads the price without copying the name. Blasto handles this for you.
- `main`, `@GET` handlers and functions exposed to JavaScript can call these helpers. Keep their own inputs and outputs simple. They cannot take or return whole records.

### Record limits

Start each record type name with `A` through `Z`. Give it a different name from any helper. A program can declare up to 32 record types, each with 1 to 16 read-only fields. Each field holds an integer, a string or a boolean. In the source preview, a field can also hold a float, bytes, an enum, a [type parameter](types.md#write-one-helper-for-many-types), a list, a map, a set or [another record](types.md#put-records-and-lists-inside-each-other). In a release, records cannot contain lists or other records. Use `let` if you need to replace the whole object. A previous copy keeps its original values.

For `suggest-tests`, choose a helper that takes individual values and returns one. You can write tests for record helpers directly, as in `test(price(tea()) === 4);`. Automatic repair is unavailable in files that declare records.

## Sort, group and pair a list

**Source preview after 0.6.0.** Show the cheapest snack first, then split the names into tables of two.

```blasto
interface Snack { name: string; price: u32; }

function main(): void {
    const names = ["Cake", "Tea", "Milk"];
    const prices: u32[] = [6, 4, 3];
    const snacks: Snack[] = names.zip(prices, (name, price) => ({ name, price }));
    for (const snack of snacks.sortBy(snack => snack.price)) {
        console.log(snack.name, " ", snack.price);
    }
    for (const table of names.sort().chunk(2)) {
        console.log(table.join(" and "));
    }
}
```

```output
Milk 3
Tea 4
Cake 6
Cake and Milk
Tea
```

| Call | Result |
| --- | --- |
| `items.sort()` | The items from low to high. It works on numbers, text and booleans. |
| `items.sortBy(item => item.price)` | The items in order of the number, text or boolean you pick. Equal ones keep their order. |
| `items.reverse()` | The items from last to first. |
| `items.unique()` | One of each item. The first one stays. |
| `items.chunk(2)` | Lists of up to two items each. |
| `items.zip(others)` | Pairs from two lists of the same type. It stops at the shorter list. |
| `items.zip(others, (a, b) => ...)` | One value for each pair. The two lists can have different types. |
| `items.flatMap(item => item.tags)` | The lists from each item, joined into one. |
| `items.contains(item)` | Whether an equal item is there. `includes` does the same. |
| `items.indexOf(item) ?? 0` | The position of the first equal item. |
| `items.any(check)` and `items.all(check)` | Other names for `some` and `every`. |

- **Each call gives a new list and leaves the old one alone.** In JavaScript, `sort` and `reverse` change the list. In Blasto, write `const sorted = names.sort();`. Using `names.sort();` by itself is an error.
- `sort` puts numbers in number order and compares text by its characters, so capital letters come first.
- There may be no match, so `indexOf` needs a fallback after `??` or an `if` binding with `else`.
- `chunk(0)` stops the program.
- A new list has the usual [limits](#growable-list-limits).

## Grow a shopping list

You put two cartons of milk on your [shopping list](https://github.com/blastoinc/blasto/blob/main/examples/groceries.blasto). You check off the second carton and remove the first. Is the remaining carton checked off? The program prints `true`.

```blasto
interface Item { name: string; bought: boolean; }

/// Check off the second carton and remove the first.
function milk_bought(): boolean {
    let cart: Item[] = [];
    const milk: Item = { name: "Milk", bought: false };
    cart.push(milk);
    cart.push(milk);
    cart[1] = { name: "Milk", bought: true };
    cart.remove(0);
    const remaining = cart[0];
    return remaining.bought;
}

test(milk_bought() === true);

function main(): void {
    console.log(milk_bought());
}
```

```output
true
```

- `let cart: Item[] = [];` starts an empty list. The type before `[]` tells Blasto what the list can hold.
- `push` adds one item at the end. The two cartons have the same name, so use their positions to tell them apart. Positions start at zero.
- `cart[1] = ...;` replaces the second item with a checked one. Each record stays read-only.
- `remove(0)` takes out the first carton. The second carton moves to position `0`.
- `cart.set(1, item);` also replaces the second item. To handle a missing position, use `if (cart.trySet(1, item))` with an `else` block.

### Growable list limits

- `const values = [1, 2];` makes a fixed list. `let values = [1, 2];` makes a growable one. An explicit type such as `const values: u32[] = [];` allows changes to the list while keeping the variable bound to that list.
- Use one item type per list. Choose an integer type, `string`, `boolean` or a record. A [helper can read a list](#pass-a-list-to-a-function). You cannot return a bare list from a function. In a source build after 0.6.0 you can [nest lists and store them in records](types.md#put-records-and-lists-inside-each-other).
- Each growable list holds up to 1,024 items and 1 MiB of UTF-8 text in total, including text in record fields. Removing an item frees its place and its share of the text limit. A plain update stops the calculation when it exceeds either limit.
- Read `cart.length` for the current count. Use `cart.includes("Milk")` to check whether a list of strings contains that exact item. Use `if (const item = cart[i])` when an item might be missing. It also works on a read-only view. Reading, assigning or removing at a missing position stops the calculation. To handle a missing value in one line, use `const first = names[0] ?? "No guests";`. Blasto only evaluates the fallback when the position is missing.
- Use `for...of` or `JSON.stringify` with either kind of list. A list of strings also works with `.join("")` and template loops.
- `const view = cart;` gives you a read-only view. Finish using it before changing `cart`. Finish a loop over the list before changing its contents.

## Keep the list after a failed edit

You have one item in your cart. Someone tries to remove the second item. [This program](https://github.com/blastoinc/blasto/blob/main/examples/remove-item.blasto) explains what happened and shows that the milk is still there.

```blasto
function main(): void {
    let cart: string[] = [];
    cart.push("Milk");

    if (cart.tryRemove(1)) {
        console.log("Removed.");
    } else {
        console.log("No second item.");
    }
    console.log(JSON.stringify(cart));
}
```

```output
No second item.
["Milk"]
```

Change `1` to `0` to remove the first item. Now you see `Removed.` and an empty list, `[]`.

- `if (cart.tryRemove(1))` attempts one edit. The first block runs after success. The final `else` block handles failure with the list unchanged.
- Use `tryPush` when the list might be full, `trySet` when a replacement might be too large or the item might be missing, and `tryRemove` when the position might be missing.
- Write the edit as a statement on the original mutable list. You cannot put it inside a calculation or change the list during a loop over it. Check the inputs separately. If calculating the position fails, the edit never starts.

## Read one ticket from JSON

**Source preview after 0.5.0.** The [ticket reader](https://github.com/blastoinc/blasto/blob/main/examples/read-ticket.blasto) shows seat 7 for the first ticket. The second ticket has no seat number, so it asks you to check it.

```blasto
interface Ticket { seat: u32; }

/// Show the seat number or ask for a valid ticket.
function readTicket(saved: string): string {
    if (const ticket: Ticket = JSON.parse(saved)) {
        return `Seat ${ticket.seat}`;
    } else {
        return "Check your ticket.";
    }
}

test(readTicket('{"seat":7}') === "Seat 7");
test(readTicket('{}') === "Check your ticket.");

function main(): void {
    console.log(readTicket('{"seat":7}'));
    console.log(readTicket('{}'));
}
```

```output
Seat 7
Check your ticket.
```

- `Ticket` tells Blasto which fields to expect. Use `Ticket` for one object and `Ticket[]` for a list. Each field must match the type in the interface. In a source build after 0.6.0 that can be [another object or a list](types.md#put-records-and-lists-inside-each-other).
- For one ticket, Blasto reads exactly one object. It accepts the fields in any order. Missing, extra or repeated fields, a wrong type, an integer outside its range or a second JSON value all take the `else` branch. The first branch gets a complete ticket.
- To give a separate message for large files, write `else (const tooBig) { return tooBig ? "Try a smaller file." : "Check your ticket."; }`. For a single object, `tooBig` is true only when the input exceeds 1 MiB of UTF-8 text, including spaces.
- If invalid data should stop the call, write `const ticket: Ticket = JSON.parse(saved);`. Both forms accept `let` if you want to replace the whole ticket later.
- Browser functions accept up to 4,096 bytes per string argument. The browser checks this before your function receives the text.

## Reopen a saved list

Yesterday you wrote down milk. Today you want to add bread. The saved text `["Milk"]` is a list written as JSON.

```blasto
/// Add bread to the groceries we saved yesterday.
function add_bread(saved: string): string {
    let cart: string[] = JSON.parse(saved);
    cart.push("Bread");
    return JSON.stringify(cart);
}

test(add_bread("[]") === `["Bread"]`);
test(add_bread(`["Milk"]`) === `["Milk","Bread"]`);

function main(): void {
    console.log(add_bread(`["Milk"]`));
}
```

```output
["Milk","Bread"]
```

1. `JSON.parse(saved)` reads the text. The `string[]` in the declaration means every item must be a string.
2. `cart.push("Bread");` adds bread at the end.
3. `JSON.stringify(cart)` turns the updated list back into text. Your app decides where to save it.

Use `JSON.parse` with a list type to start a growable list. For a list of records, each object must have every declared field exactly once, in any order. Extra fields, wrong types, out-of-range integers, decimals and `null` are rejected. So is a list inside the list, unless a source build after 0.6.0 reads a type such as `string[][]`. Strings can contain Unicode and JSON escapes.

The input limit is 1 MiB of UTF-8 text including spaces and punctuation. The [list limits](#growable-list-limits) still apply. A browser function accepts up to 4,096 bytes per string input. A plain `let` declaration stops the call on invalid data. Use `if (const …)` to decide how to respond. Keep the original until the call succeeds. This [example](https://github.com/blastoinc/blasto/blob/main/examples/reload.blasto) reads text you pass in and never opens a file.

### Find a mistake in a saved list

In a native or WASI command, a plain `JSON.parse` stops at the first problem. For example, [try a number instead of a name](cli.md#find-the-bad-item). The message counts items from 1. List access in your code still starts at 0.

For records, Blasto can name a missing or repeated field and say which field needs a different value. It uses names from your program. It leaves out values and unknown names from the file. A problem with the whole list, such as a missing opening bracket, has no item number.

Use `if (const …)` for your own response. The failure branch runs quietly. It can [check whether the list was too big](#check-the-list-size). A browser call without that check can throw a generic error.

## Handle a damaged list

An empty list is fine. A file with a missing closing bracket needs attention. Try the [first item example](https://github.com/blastoinc/blasto/blob/main/examples/first-item.blasto) to see the difference.

```blasto
/// Show the first item, or explain why there is none.
function first_item(saved: string): string {
    if (const items: string[] = JSON.parse(saved)) {
        if (const first = items[0]) { return first; } else { return "Your list is empty."; }
    } else {
        return "Check your list.";
    }
}

test(first_item(`["Milk","Bread"]`) === "Milk");
test(first_item("[]") === "Your list is empty.");
test(first_item("[") === "Check your list.");

function main(): void {
    console.log(first_item(`["Milk","Bread"]`));
    console.log(first_item("[]"));
    console.log(first_item("["));
}
```

```output
Milk
Your list is empty.
Check your list.
```

- The outer `if (const …)` reads the whole list. Invalid JSON, wrong types or too many items take the outer `else` and print `Check your list.` No partial list reaches either block.
- The inner `if (const …)` looks for the first item. It returns `Milk` when the list starts with milk. An empty list takes the inner `else`.
- Each name exists only in its success block. Give the failure case its own `else`. To update a newly parsed list, use `if (let items: string[] = JSON.parse(saved))`.
- Each `if (const …)` handles just one operation. Errors while calculating the position or preparing the text still stop the call. A browser or `@stdin` can reject input before your code runs.
- In `main`, `fail("Check your list.");` ends a command with an error. See [how to stop a save](cli.md). Programs using guarded reads, checked updates or `fail` stay outside automatic expression repair.

### Check the list size

A list of names should contain text. If someone enters a number, ask them to check the names. If the list is too long, ask for a shorter one.

```blasto
/// Check the names before saving a new list.
function checkNames(saved: string): string {
    if (const names: string[] = JSON.parse(saved)) {
        return "Ready";
    } else (const tooBig) {
        return tooBig ? "Try a smaller list." : "Check the names.";
    }
}

test(checkNames("[]") === "Ready");
test(checkNames("[7]") === "Check the names.");

function main(): void {
    console.log(checkNames(`["Sam"]`));
    console.log(checkNames("[7]"));
}
```

```output
Ready
Check the names.
```

The name in `else (const tooBig)` holds a read-only `boolean`. Pick your own name and use it only inside that block. The [save example](https://github.com/blastoinc/blasto/blob/main/examples/check-list.blasto) uses the same check in `main`.

- `true` means the JSON text exceeded 1 MiB or adding the next item exceeded a list limit. Exactly 1,024 names fit if the text fits.
- `false` means Blasto found bad data, such as a missing bracket or a number in a list of names.

Blasto checks the input size first. Then it reads each item before trying to add it. A bad name at position 1,025 still gives `false`. No partial list is returned. A browser or `@stdin` can reject a large input before the program runs.

Use this optional name only after a guarded `JSON.parse` with `const` or `let`. Keep a plain `else` for one message that covers both cases.

## Names and strings

A shipping label can span two lines. Use `\n` for a line break and `\"` for a quote.

```blasto
function main(): void {
    console.log("Box \"A\"\nShelf 2");
}
```

```output
Box "A"
Shelf 2
```

Use single or double quotes for short strings. Write Unicode directly. Use backticks for multiline strings or interpolation. Ordinary strings cannot contain literal line breaks.

Names are case-sensitive. Start with an ASCII letter or underscore, then use letters, digits or underscores. Avoid built-in types and keywords such as `function`, `const`, `let`, `return`, `if` and `else` when choosing names.

Whitespace separates tokens. Newlines do not end statements. Outside strings, `//` starts a comment through the end of the line. A `///` comment above a function adds [documentation](documentation.md).

## Typed arguments

A group of three arrives when four seats are available. The [gate example](https://github.com/blastoinc/blasto/blob/main/examples/gate.blasto) takes a name, the available seats and the group size, in that order.

```sh
target/release/blasto run examples/gate.blasto -- Alex 4 3
```

```output
Alex
```

The declaration is `function main(name: string, seats: u16, group: u16): void`. The `--` separates compiler options from program inputs. Try `Alex 2 3` to get `Waitlist`. A saved executable takes the arguments directly.

Use UTF-8 text for `string`, lowercase `true` or `false` for `boolean` and decimal digits for integers. Missing, extra or invalid arguments to a parameterized `main` cause exit status 2. A `string` helper can return a string literal, text from an input or new text it builds.

### Read text from a pipe or file

A command can pass text to your program through standard input. In `function main(@stdin saved: string, item: string): void`, the first parameter gets the incoming text. The second gets the item you type after the program name. See [add bread to a saved list](cli.md).

- Mark a single `string` parameter of `main` with `@stdin`. Place it anywhere in the argument list. Helpers, tests and web handlers cannot read standard input.
- Blasto checks the other arguments first. It reads until the sender closes the stream and keeps spaces and line breaks. Empty input gives an empty string.
- Redirect a file or pipe text in. A terminal, invalid UTF-8, read error or more than 1 MiB of input stops the command before the body runs. No file path goes to Blasto through `@stdin`.
- Keep files that read standard input out of automatic expression repair.

## More kinds of values

**Source preview.** Newer builds also have [numbers with a fraction](types.md#use-numbers-with-a-fraction), [maps and sets](types.md#count-by-name-with-a-map), [enums with `match`](types.md#handle-every-case-with-an-enum), [type parameters](types.md#write-one-helper-for-many-types) and [bytes](types.md#work-with-bytes). Published packages up to 0.6.0 do not have them.

## Integers and evaluation

Pack seven apples into bags of three. Division gives the number of full bags. The remainder gives the apples left over.

```blasto
function main(): void {
    const apples = 7;
    console.log(apples / 3);
    console.log(apples % 3);
}
```

```output
2
1
```

Use `u8`, `u16`, `u32` or `u64` for nonnegative numbers. Use `i8`, `i16`, `i32` or `i64` when negative values are possible. The number in the type is its width in bits. For example, `u8` holds 0 through 255 and `i8` holds −128 through 127.

Write decimal digits without separators, suffixes or base prefixes. In the source preview, a decimal point or an exponent makes [a float](types.md#use-numbers-with-a-fraction). The surrounding expression, parameter or result can determine a number's type. Otherwise it defaults to `i32`. Arithmetic needs matching types.

Use parentheses to group calculations. Unary minus comes first, then `*`, `/` and `%`, then `+` and `-`. Operators at the same level group left to right. Arguments and operands evaluate left to right. Division truncates toward zero. A nonzero remainder has the sign of the first number.

### Find the division that failed

Twenty-five apples fill eight bags of three. Four bags fit in each crate, so you can fill two crates.

```blasto
function crates(apples: u32, perBag: u32, perCrate: u32): u32 {
    return apples / perBag / perCrate;
}

function main(): void {
    console.log(crates(25, 3, 4));
}
```

```output
2
```

**Source preview after 0.5.0.** Try `crates(25, 3, 0)`. Native and WASI command-line programs stop with `division by zero in crates at line 2, column 28`. That points to the second `/`. With `crates(25, 0, 4)`, the first division fails at column 19. Check that both sizes are positive before packing.

### Count full bags and crates

Twenty-five apples fill two crates. Each `/=` divides the current count and saves the whole number of bags or crates in `total`.

```blasto
function crates(apples: u32, perBag: u32, perCrate: u32): u32 {
    let total = apples;
    total /= perBag;
    total /= perCrate;
    return total;
}

function main(): void {
    console.log(crates(25, 3, 4));
}
```

```output
2
```

**Source preview after 0.5.0.** With `crates(25, 3, 0)`, native and WASI command-line programs report `division by zero in crates at line 4, column 11`. That points to the `/=` that counts crates. With `crates(25, 0, 4)`, the first `/=` fails on line 3 while counting bags.

### Undo a sale

Put six apples back in stock after a canceled sale. The sale changed the count by −6. The minus sign in `-change` reverses that change.

```blasto
function reverse(change: i8): i8 {
    return -change;
}

function main(): void {
    console.log(reverse(-6));
}
```

```output
6
```

**Source preview after 0.5.0.** Try `reverse(-128)`. The change of −128 fits in an `i8`, but adding back 128 apples exceeds its limit of 127. Native and WASI command-line programs report `negation overflow in reverse at line 2, column 12`. That points to the minus sign in `-change`. To handle larger sales, change both `i8` types to `i16`.

### Measure a stock change

Six apples leave the shop in a sale. Later, six arrive in a delivery. The stock changes by −6 and then by 6. Use `Math.abs` to see how many apples moved each time.

```blasto
function moved(change: i64): i64 {
    return Math.abs(change);
}

function main(): void {
    console.log(moved(-6));
    console.log(moved(6));
}
```

```output
6
6
```

**Source preview after 0.5.0.** The smallest `i64` represents a loss one apple larger than the biggest gain that fits. For that loss, native and WASI command-line programs report `absolute value overflow in moved at line 2, column 12`. That points to the start of `Math.abs`. If you use `Math.abs(change / shops)` and `shops` is zero, the message points to the `/` instead.

### Limit a stock change

Four apples fit on the shelf. A delivery of six adds four. A sale takes apples away, so it adds none. Use `Math.clamp` to keep the number you add between zero and the space left.

```blasto
function shelve(change: i64, limit: i64): i64 {
    return Math.clamp(change, 0, limit);
}

function main(): void {
    console.log(shelve(6, 4));
    console.log(shelve(-2, 4));
}
```

```output
4
0
```

**Source preview after 0.5.0.** A full shelf has a limit of zero. Try `shelve(6, -1)` and the upper limit falls below zero. Native and WASI command-line programs report `Math.clamp limits reversed in shelve at line 2, column 12`. That points to the start of the call. If `change / shops` fails inside the call, the message points to the `/` instead.

### Reverse a stock change

Add three apples back to each shop. The shopkeeper recorded a loss of six apples split evenly between two shops. The first division finds each shop’s share of the loss. Dividing by −1 reverses the change.

```blasto
function undoChange(change: i8, shops: i8): i8 {
    let each = change / shops;
    each /= -1;
    return each;
}

function main(): void {
    console.log(undoChange(-6, 2));
}
```

```output
3
```

**Source preview after 0.5.0.** Try `undoChange(-128, 1)`. A single shop would need to add back 128 apples, but `i8` only goes up to 127. Native and WASI command-line programs report `division overflow in undoChange at line 3, column 10` at the `/=`. With `undoChange(-128, 0)`, the first division fails instead with `division by zero in undoChange at line 2, column 23`. Use a positive shop count that divides the change evenly.

### Find the pack size that failed

One apple is left over. Start with 25 apples and fill two packs of ten. Five apples remain. Fill one pack of four.

```blasto
function leftovers(apples: u32, large: u32, small: u32): u32 {
    return apples % large % small;
}

function main(): void {
    console.log(leftovers(25, 10, 4));
}
```

```output
1
```

**Source preview after 0.5.0.** Try `leftovers(25, 10, 0)`. Native and WASI command-line programs report `remainder by zero in leftovers at line 2, column 27`. The second `%` points to the small pack size. With `leftovers(25, 0, 4)`, the first `%` fails at column 19.

### Count the apples left over

One apple is left over. Each `%=` updates the count in `left`. Packing 25 apples in groups of ten leaves five. Packing those five in groups of four leaves one.

```blasto
function leftovers(apples: u32, large: u32, small: u32): u32 {
    let left = apples;
    left %= large;
    left %= small;
    return left;
}

function main(): void {
    console.log(leftovers(25, 10, 4));
}
```

```output
1
```

**Source preview after 0.5.0.** With `leftovers(25, 10, 0)`, native and WASI command-line programs report `remainder by zero in leftovers at line 4, column 10`. That points to the `%=` for small packs. With `leftovers(25, 0, 4)`, the first `%=` fails on line 3.

### Count loose apples at two shops

The two shops have one fewer loose apple between them. The east shop gained seven apples and the west shop lost five. With packs of three, that leaves one extra loose apple in the east and two fewer in the west.

```blasto
function looseChange(east: i8, west: i8, pack: i8): i16 {
    const first = east % pack;
    let second = west;
    second %= pack;
    return i16(first) + i16(second);
}

function main(): void {
    console.log(looseChange(7, -5, 3));
}
```

```output
-1
```

Use a positive pack size. Each shop’s change fits in `i8`. Adding the remainders as `i16` leaves room for both.

**Source preview after 0.5.0.** Try `looseChange(4, -128, -1)`. Dividing −128 by −1 would give 128, outside the `i8` range. Blasto stops even though the remainder would be zero. Native and WASI command-line programs report `remainder overflow in looseChange at line 4, column 12` at `%=`. With `looseChange(-128, 4, -1)`, the first `%` fails on line 2, column 24. A zero pack size gives `remainder by zero` at that first `%`.

### Find the multiplication that overflowed

Two crates hold 24 apples. Each crate has four bags, and each bag has three apples.

```blasto
function apples(crates: u8, perCrate: u8, perBag: u8): u8 {
    return crates * perCrate * perBag;
}

function main(): void {
    console.log(apples(2, 4, 3));
}
```

```output
24
```

**Source preview after 0.5.0.** Try `apples(8, 4, 8)`. The 32 bags fit in a `u8`, but 256 apples exceed its limit of 255. Native and WASI command-line programs report `multiplication overflow in apples at line 2, column 30`. That points to the second `*`. With `apples(16, 16, 1)`, the bag count already exceeds the limit at the first `*` in column 19.

### Follow a running count

The same two crates hold 24 apples. Start with the number of crates. Each `*=` multiplies the current count and saves the result in `total`.

```blasto
function apples(crates: u8, perCrate: u8, perBag: u8): u8 {
    let total = crates;
    total *= perCrate;
    total *= perBag;
    return total;
}

function main(): void {
    console.log(apples(2, 4, 3));
}
```

```output
24
```

**Source preview after 0.5.0.** With `apples(8, 4, 8)`, native and WASI command-line programs report `multiplication overflow in apples at line 4, column 11`. The second `*=` tries to turn 32 bags into 256 apples. With `apples(16, 16, 1)`, the first `*=` fails on line 3 while counting bags.

### Count the apples still in stock

Three apples remain after two sales. The shop starts with eight apples and sells three in the morning and two in the evening. Each `-=` subtracts a sale from `left`.

```blasto
function inStock(apples: u8, morning: u8, evening: u8): u8 {
    let left = apples;
    left -= morning;
    left -= evening;
    return left;
}

function main(): void {
    console.log(inStock(8, 3, 2));
}
```

```output
3
```

**Source preview after 0.5.0.** Try `inStock(4, 3, 2)`. Only one apple remains for the evening sale. A `u8` cannot hold a negative count, so native and WASI command-line programs report `subtraction overflow in inStock at line 4, column 10`. With `inStock(2, 3, 2)`, the morning sale fails at the first `-=` on line 3.

### Count apples after two deliveries

The shop has eight apples after two deliveries. It starts with three and receives three in the morning and two in the evening. Each `+=` adds a delivery to `total`.

```blasto
function restock(apples: u8, morning: u8, evening: u8): u8 {
    let total = apples;
    total += morning;
    total += evening;
    return total;
}

function main(): void {
    console.log(restock(3, 3, 2));
}
```

```output
8
```

**Source preview after 0.5.0.** Try `restock(251, 3, 2)`. The evening delivery brings the count to 256, one more than a `u8` can hold. Native and WASI command-line programs report `addition overflow in restock at line 4, column 11`. With `restock(253, 3, 2)`, the morning delivery fails at the first `+=` on line 3.

### Count apples one at a time

The shop has five apples after adding two to a basket of three. Both `total++` and `++total` add one apple.

```blasto
function addTwo(apples: u8): u8 {
    let total = apples;
    total++;
    ++total;
    return total;
}

function main(): void {
    console.log(addTwo(3));
}
```

```output
5
```

**Source preview after 0.5.0.** Try `addTwo(254)`. The first apple brings the total to 255, the largest number a `u8` can hold. The second apple takes it over the limit. Native and WASI command-line programs report `addition overflow in addTwo at line 4, column 5`. With `addTwo(255)`, the first apple already exceeds the limit. The error points to the `++` on line 3, column 10.

### Take apples out of a basket

One apple remains after you take two from a basket of three. Both `total--` and `--total` remove one apple.

```blasto
function removeTwo(apples: u8): u8 {
    let total = apples;
    total--;
    --total;
    return total;
}

function main(): void {
    console.log(removeTwo(3));
}
```

```output
1
```

**Source preview after 0.5.0.** Try `removeTwo(1)`. The first apple empties the basket. Taking another would give a negative count, which a `u8` cannot hold. Native and WASI command-line programs report `subtraction overflow in removeTwo at line 4, column 5`. With `removeTwo(0)`, the basket starts empty. The error points to the first `--` on line 3, column 10.

## Checked conversions

A store has eight books and receives three more. Convert the delivery count to `u32` before adding it to the store total.

```blasto
function restock(stock: u32, delivery: u8): u32 {
    return stock + u32(delivery);
}

function main(): void {
    console.log(restock(8, 3));
}
```

```output
11
```

`u32(delivery)` and `checked_u32(delivery)` both check that the value fits. For example, converting a negative number to `u32` fails. Overflow, division or remainder by zero, and invalid conversions can stop compilation or execution even with `--release`.

### Print a stock label

A box holds 12 apples. The shop counts them with a `u16`, but the label printer takes a `u8`. Use `u8(count)` to check that the count fits.

```blasto
function label(count: u16): u8 {
    return u8(count);
}

function main(): void {
    console.log("Apples ", label(12));
}
```

```output
Apples 12
```

**Source preview after 0.5.0.** Try `label(255)`. That is the largest count the printer accepts. With `label(256)`, native and WASI command-line programs report `invalid decimal or integer out of range for u8 in label at line 2, column 12`. The message points to `u8` and leaves out the count. To handle a larger box yourself, use a guard such as `if (const small = u8(count))` and choose what to do in `else`.

### Turn a number into text

**Source preview after 0.5.0.** Turn seat number 7 into the text `"7"` so you can add it to a label.

```blasto
function main(): void {
    const seat: u32 = 7;
    const label = "Seat " + seat.toString();
    console.log(label);
}
```

```output
Seat 7
```

Call `.toString()` with no arguments. Integers use decimal digits, booleans become `"true"` or `"false"`, and strings keep their text. The original value stays the same. Adding text and a number directly still fails.

### Read a number from text

A customer types a quantity into a form. Accept a whole number or ask them to try again.

```blasto
function main(): void {
    const answer = " 12 ";
    if (const count = u32(answer.trim())) {
        console.log(count);
    } else {
        console.log("Enter a whole number.");
    }
}
```

```output
12
```

All eight integer types accept strings of decimal digits from `0` to `9`. Leading zeroes are fine. Signed types accept a leading minus. Empty text, a leading plus, spaces, fractions and numbers outside the type’s range fail. Trim spaces first if you want to accept them. Typed command-line arguments still accept a leading plus.

Use `if (const …)` for input that might be wrong. A direct call such as `u32("12")` stops the program if conversion fails. The error leaves out the input text. AI replacement expressions keep their existing numeric conversions only.

Try [adding expenses from a file](https://github.com/blastoinc/blasto/blob/main/examples/expenses.blasto). Each line holds one whole-dollar amount. The program skips blank lines and prints the total only when all entries are valid. It uses a larger type for the total. The example uses [the list limit](#growable-list-limits) of 1,024 parts including blank lines and the empty part after a final newline.

```sh
printf '4\n5\n' | target/release/blasto examples/expenses.blasto
```

This prints `9`. Try changing `5` to `five`. You should see `Check the amount on each line.` and no total.

### Ignore a negative delivery

The store starts with eight books. Three more bring the total to eleven. If someone enters a negative delivery, keep the original count.

```blasto
/// Add a delivery only when the count is nonnegative.
function restock(stock: u32, delivery: i32): u32 {
    if (const count = u32(delivery)) { return stock + count; } else { return stock; }
}

test(restock(8, 3) === 11);
test(restock(8, -1) === 8);

function main(): void {
    console.log(restock(8, 3));
    console.log(restock(8, -1));
}
```

```output
11
8
```

When the number fits in `u32`, the first block gets a read-only value called `count`. Otherwise the `else` block runs. This works with every integer type and its `checked_` spelling. The check covers only the conversion. The addition can still overflow.

**Source preview after 0.5.0.** If a delivery would bring the total above the largest `u32`, native and WASI command-line programs report `addition overflow in restock at line 3, column 53`. The column points to the `+` in `stock + count`. Use a larger type for the total if you need to count more books.

## Booleans and conditions

Use a ternary to choose a message when a room fills up.

```blasto
function room(seats: u32, guests: u32): string {
    const fits = guests <= seats;
    return fits ? "Welcome" : "Waitlist";
}

function main(): void {
    console.log(room(4, 3));
    console.log(room(2, 3));
}
```

```output
Welcome
Waitlist
```

`fits` has type `boolean`. Its value is `true` or `false`. The condition before `?` chooses the first value if true and the second if false. Both values must have the same type. Only the selected branch runs.

Use `===`, `!==`, `<`, `<=`, `>` or `>=` to compare values of the same type. Arithmetic comes first. Compare two values at a time. Strings compare in dictionary order by their UTF-8 bytes. For booleans, `false` comes before `true`. Printing a boolean uses lowercase text.

Use `if (n !== 0)` to test a number. Boolean arithmetic is unavailable. `u8(fits)` gives 1 for true or 0 for false. A [web handler](web.md) can use booleans internally while keeping its route inputs and result within the supported types.

## Combine conditions

We go to the park on a day off if it is dry. Change `raining` to `true` and the program prints `Home`.

```blasto
function main(): void {
    const raining = false;
    const weekend = true;
    const holiday = false;
    const go_out = !raining && (weekend || holiday);
    console.log(go_out ? "Park" : "Home");
}
```

```output
Park
```

- `!raining` reverses the answer. It is true when the weather is dry.
- `weekend || holiday` is true when either or both are true.
- `&&` requires both dry weather and a day off.

These operators require `boolean` values. Blasto checks the left side first. A false left side skips the right side of `&&`. A true left side skips the right side of `||`. Both sides must still pass type checking.

Use parentheses to group conditions. A list lookup comes first. Then come `!` and unary minus, arithmetic, comparisons, `&&` and finally `||`. To reverse a comparison, write `!(guests > seats)`.

## Tests

Each bicycle needs two wheels. Test an empty bike rack and a rack with three bikes.

```blasto
function wheels(bikes: u32): u32 {
    return bikes * 2;
}

test(wheels(0) === 0);
test(wheels(3) === 6);

function main(): void {
    console.log(wheels(3));
}
```

```output
6
```

`blasto run` checks the types of tests and runs `main`. Run `target/release/blasto test main.blasto --json` to execute the tests and skip `main`.

Write `test(left === right);` outside functions. Both values must have the same type. The first outer `===` separates the actual and expected values. The expected value can be a conditional expression, as in `test(1 === true ? 1 : 2);`. Wrap an equality on the left in parentheses, as in `test((2 === 3) === false);`.

## Test a rule across several prices

If you buy nothing, the cart should cost $0. The [empty cart example](https://github.com/blastoinc/blasto/blob/main/examples/empty-cart.blasto) checks that rule for 16 prices.

```blasto
/// A cart with no items costs nothing.
function total(price: u32, quantity: u32): u32 {
    return price * quantity;
}

test(total(2, 2) === 4);
test.each(0, 16, price => total(price, 0) === 0);

function main(): void {
    console.log(total(5, 0));
}
```

```output
0
```

Run `target/release/blasto test examples/empty-cart.blasto`. Expect `17 passed, 0 failed`. The first test checks two $2 items. The rule checks the empty cart once for each whole-dollar price from $0 through $15. The upper bound, 16, is excluded.

In a copy, change `price * quantity` to `price + quantity`. Two plus two still gives four. The first empty cart that fails is `total(1, 0)`. Blasto shows which calls failed and points back to the rule. A [suggested fix](fix.md#keep-a-rule-during-a-fix) must pass every case. The checks cover the prices you chose. They say nothing about $16 or higher.

For a helper that returns an uppercase label for each box, `test.each(1, 3, n => label("tea", n) === "TEA");` checks boxes 1 and 2. You can use double-quoted text both as an input and as the expected answer.

### Limits for test ranges

- Use one direct call to a helper. Use the range variable in at least one argument. Each argument and the expected answer can be that variable, a nonnegative whole number, a boolean or text in single or double quotes. Use ordinary tests for template strings and calculations. Keep the comparison within 512 bytes.
- Use two nonnegative whole numbers that fit in `u64`. The end must be greater than the start. Every call and answer must fit the helper’s types. All ranges together can produce up to 256 cases, including any hidden ranges. Ordinary tests do not count toward this limit.
- Each value counts as one test in `test --json`, `test --coverage` and `doc --affected`. Run `test` to check the range. `test --doc` runs examples in comments separately. Like other tests, a range adds no work to a running app.

## Group helpers with namespaces

If a local variable and a namespace share a name, a built-in method such as `city.trim()` acts on the local value. Outside its scope, the same call can refer to a helper in the `city` namespace.

Two books cost $10. With delivery, the bill comes to $12. In [totals.blasto](https://github.com/blastoinc/blasto/blob/main/examples/totals.blasto), both helpers use the short name `total`. The part before the dot tells you which total you’re asking for.

```blasto
/// Each book costs $5.
function cart.total(books: u32): u32 {
    return books * 5;
}

/// Add $2 for delivery.
/// test(invoice.total(1) === 7);
function invoice.total(books: u32): u32 {
    return cart.total(books) + 2;
}

test(cart.total(2) === 10);
test(invoice.total(2) === 12);

function main(): void {
    console.log(cart.total(2));
    console.log(invoice.total(2));
}
```

```output
10
12
```

- `cart` and `invoice` are **namespaces**. Write one prefix and one dot, with no spaces around the dot. Use the full name in every call and test, even inside the same namespace.
- Define a dotted helper in the file that calls it. To share its result in the source preview, export both the dotted helper and a plain helper that calls it. Import the plain helper. Avoid the prefixes `console`, `html`, `Math` and `JSON` for your own functions.
- Keep plain names for `main`, `@GET` handlers and functions exposed to JavaScript. They can call helpers such as `invoice.total`. AI repairs cannot yet target a helper with a dotted name.

## Built-in functions

Use `target/release/blasto` for the examples. Run `target/release/blasto doc --builtins` to list the functions and examples in your build. For HTML templates, try [shops.blasto](https://github.com/blastoinc/blasto/blob/main/examples/shops.blasto).

Send a list of three prices as JSON. Blasto creates a string containing the prices. The same code runs on your computer or in WebAssembly.

```blasto
function main(): void {
    const prices = [4, 3, 2];
    console.log(JSON.stringify(prices));
}
```

```output
[4,3,2]
```

`JSON.stringify` accepts strings, integers and booleans. It can also encode fixed and growable lists of those values. It writes compact JSON. Slashes and non-ASCII letters use escapes, matching the default PHP encoder on the [supported inputs](migration.md). In the source preview it can also write [floats, bytes, enums, maps and sets](types.md). Custom encoding options are unavailable.

You can also send a record or a list of records. The fields appear in the order you declared them. Here, `name` still comes first in the JSON even though we filled in the price first.

```blasto
interface Product { name: string; price: u32; }

function main(): void {
    const tea: Product = { price: 4, name: "Tea" };
    console.log(JSON.stringify(tea));
}
```

```output
{"name":"Tea","price":4}
```

### Build a web page

Give **Tea & Cake** a heading. The browser shows the shop name with an ampersand. In the HTML you’ll see `&amp;` because Blasto escapes the name automatically.

```blasto
function main(): void {
    const shop = "Tea & Cake";
    console.log(html.template("<h1>{{ shop }}</h1>"));
}
```

```output
<h1>Tea &amp; Cake</h1>
```

### HTML templates

Use `html.template` in any `.blasto` file. Put the HTML in quotes or backticks. The compiler checks the names. The result is a string you can return, save or print.

The same template syntax works on the command line, in the browser, on a standalone server, in a Cloudflare Worker and in CGI. An `@GET` handler returns the string inside JSON. To build a complete HTML page, print the result at build time like the [ticket desk](https://github.com/blastoinc/blasto/blob/main/examples/browser/page.blasto).

- `{{ shop }}` fills in a string, whole number or boolean. Blasto escapes `&`, `<`, `>` and both kinds of quotes once. Pass the original value.
- Use one name at a time. Do calculations and call functions in Blasto first, then use the result’s name in the template.
- Keep tags and quoted attributes fixed. Use placeholders only for visible text. Keep scripts and styles separate. There is no option to insert a value as raw HTML.

Show whether the shop is open. Change `open` to `false` to see **Closed**.

```blasto
function main(): void {
    const open = true;
    console.log(html.template("<p>{% if open %}Open{% else %}Closed{% endif %}</p>"));
}
```

```output
<p>Open</p>
```

The condition must be a boolean. Close each branch’s HTML tags inside that branch. In [the ticket desk](https://github.com/blastoinc/blasto/tree/main/examples/browser), `{% if cgi %}` chooses the price address when the page is built. The browser uses the same JavaScript in both cases.

Make one list item for each shop. In [shops.blasto](https://github.com/blastoinc/blasto/blob/main/examples/shops.blasto), the line break after `</li>` repeats with each name.

```blasto
function main(): void {
    const shops = ["Tea & Cake", "Book Nook"];
    console.log(html.template(`<ul>
{% for shop in shops %}  <li>{{ shop }}</li>
{% endfor %}</ul>`));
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

This menu has one row. The shop name stays in the first cell, even if it contains an ampersand.

```blasto
function main(): void {
    const shop = "Tea & Cake";
    console.log(html.template(`<table><tr><th scope="row">{{ shop }}</th><td>$2</td></tr></table>`));
}
```

```output
<table><tr><th scope="row">Tea &amp; Cake</th><td>$2</td></tr></table>
```

### Template limits

- Pair each opening tag with its closing tag. Use `h1` through `h6`, `p`, `ul`, `ol`, `li`, `summary`, `small`, `pre`, `b`, `span`, `div`, `strong`, `section`, `em`, `header`, `footer`, `main`, `article` or `code`. Only `br` and `hr` stand alone.
- For tables, use `table`, `caption`, `thead`, `tbody`, `tfoot`, `tr`, `th` and `td`. On a header cell (`th`), `scope` can be `"row"`, `"col"`, `"rowgroup"` or `"colgroup"`. Blasto checks that tags match. Choose the correct order for the table yourself.
- Use `aria-hidden="true"` to hide a repeated label from screen readers. The only other supported value is `"false"`.
- Use fixed, double-quoted values for `class`, `id`, `title`, `role`, `tabindex` and `aria-label`. Use each attribute at most once per tag. Keep braces and angle brackets out of attribute values. For example, write `<p class="hours">{{ hours }}</p>` inside backticks.
- HTML tags, conditions and loops can nest 16 levels deep in total. Each template can use up to 256 markers, counting both `{{ ... }}` and `{% ... %}`.

### Join text and write fixed HTML

Use a helper when several parts of a page need the same layout. Pass the original text each time. `html.template` escapes it once.

```blasto
function heading(name: string): string {
    return html.template("<h1>{{ name }}</h1>");
}

function main(): void {
    console.log(heading("Tea & Cake"));
}
```

```output
<h1>Tea &amp; Cake</h1>
```

Use `sections.join("")` to combine complete sections. For quoted attributes outside a template, `html.escape` handles special characters. Check link destinations separately. Keep untrusted values out of scripts, styles and raw markup.

Use backticks to write fixed HTML across multiple lines. For dynamic HTML, use `html.template` with `{{ name }}`. Ordinary string interpolation does no HTML escaping.

```blasto
function main(): void {
    console.log(`<header>
  <a href="/">Home</a>
</header>`);
}
```

```output
<header>
  <a href="/">Home</a>
</header>
```

Run `target/release/blasto examples/shops.blasto` from the checkout to see the HTML for a list of shops.

### Split text into a list

Three names arrive on one line. Split at each comma to get a list of three strings.

```blasto
function main(): void {
    let names: string[] = "Sam,Lee,Jo".split(",");
    console.log(names.length);
    console.log(names[0]);
}
```

```output
3
Sam
```

Use a nonempty separator. Each match ends one part. Two commas in a row leave an empty part. Splitting an empty string gives one empty part. The [guest list program](https://github.com/blastoinc/blasto/blob/main/examples/guests.blasto) trims spaces and skips blank names.

Use `if (const …)` if the separator comes from a person. You can clean the text first with `saved.trim().split(separator)`. Only the final split uses the fallback. An empty separator or a result over the [list limits](#growable-list-limits) takes the `else` branch. The plain declaration above stops the calculation in either case.

```blasto
function main(): void {
    const separator = "";
    if (const names: string[] = "Sam,Lee".split(separator)) {
        console.log(names.length);
    } else {
        console.log("Check the list and separator.");
    }
}
```

```output
Check the list and separator.
```

### Replace the dividers in a fruit list

Turn `Apple|Pear|Plum` into a label. Use `replaceAll` to change each bar to a comma and a space.

```blasto
function fruitList(saved: string): string {
    return saved.replaceAll("|", ", ");
}

function main(): void {
    console.log(fruitList("Apple|Pear|Plum"));
}
```

```output
Apple, Pear, Plum
```

**Source preview after 0.5.0.** If the new label exceeds 1 MiB of UTF-8 text, native and WASI command-line programs report `text result exceeds 1 MiB in fruitList at line 2, column 18`. The column points to the `r` in `replaceAll`.

### Tidy, search and line up text

**Source preview after 0.6.0.** Line up a small price list. `padEnd` adds spaces after the name, and `padStart` adds them before the price.

```blasto
function line(name: string, price: string): string {
    return name.trimEnd().padEnd(6, ".") + price.padStart(3);
}

function main(): void {
    console.log(line("Tea ", "4"));
    console.log(line("Cake", "12"));
}
```

```output
Tea...  4
Cake.. 12
```

| Call | Result |
| --- | --- |
| `" Tea ".trimStart()` and `" Tea ".trimEnd()` | `"Tea "` and `" Tea"`. |
| `"7".padStart(3, "0")` and `"Tea".padEnd(5, ".")` | `"007"` and `"Tea.."`. Without a second text they add spaces. |
| `"tea tea".replace("tea", "milk")` | `"milk tea"`. Only the first match changes. Use `replaceAll` for all of them. |
| `"green tea".indexOf("tea") ?? 0` | `6`, the position of the first match. |
| `"Tea".contains("ea")` | `true`. It is another name for `includes`. |
| `"Tea".toLower()` and `"Tea".toUpper()` | `"tea"` and `"TEA"`. They are other names for `toLowerCase` and `toUpperCase`. |

- There may be no match, so `indexOf` needs a fallback after `??` or an `if` binding with `else`. JavaScript gives `-1` instead.
- The length for `padStart` and `padEnd` counts characters like `.length`. Longer text stays as it is. A negative length stops the program.

### Other small functions

[Look up library functions](cli.md#look-up-library-functions) in your copy of the compiler for examples and types.

- `"Tea".bytes()` returns `3` as an `i64`. A letter can take several UTF-8 bytes. PHP’s `strlen` counts the same bytes.
- `"Café".length` returns `4` as a `u32`. Blasto counts Unicode scalar values, so a single emoji such as `"🍎"` has length 1. JavaScript counts UTF-16 units and gives 2 here.
- `"Café".charAt(3)` returns `"é"`. Count from zero. If the position might be missing, choose a fallback with `name.charAt(i) ?? "?"` or use `if (const letter = name.charAt(i))` with an `else` branch. A missing position stops the calculation without a fallback.
- `"Café".chars()` returns `4` as an `i64`. It counts Unicode scalar values. A single visible symbol can contain several of these.
- `"Café".slice(2, 4)` returns `"fé"`. Start at position 2, counting from zero, and stop before position 4. Use `"Café".substr(2, 2)` to give the number of characters instead.
- `"Tea and Tea".replaceAll("Tea", "Milk")` returns `"Milk and Milk"`. It replaces each non-overlapping match from left to right. An empty search leaves the original text unchanged.
- `"Hi".repeat(2)` returns `"HiHi"`. The count must be a nonnegative `i64`.
- `.toUpperCase()` and `.toLowerCase()` change ASCII letters. Other characters keep their original form. They correspond to PHP 8.2+ `strtoupper` and `strtolower`.
- `.trim()` removes spaces, tabs, line feeds, carriage returns, NUL and vertical tabs from both ends, like PHP’s default `trim`.
- `.includes()`, `.startsWith()` and `.endsWith()` look for text and return a boolean. Searches are case-sensitive. They correspond to `str_contains`, `str_starts_with` and `str_ends_with`.
- `"Café au lait".stripPrefix("Café ")` returns `"au lait"`. It removes one exact match at the start.
- `"menu.txt.txt".stripSuffix(".txt")` returns `"menu.txt"`. It removes one exact match at the end. Both functions keep the original text if the match is missing or the second string is empty.
- `Math.clamp(12, 0, 10)` returns `10`. It keeps the value between the two limits, inclusive. All three numbers are `i64`. Putting the higher limit first stops the calculation.
- `Math.min` and `Math.max` compare two `i64` numbers. `Math.abs` takes one `i64`. The most negative number has no positive `i64` counterpart and causes an overflow. Use the [PHP importer](migration.md) only when these limits fit your data.

The result of string `+`, `JSON.stringify`, `.join()`, `.slice()`, `.repeat()`, `.replace()`, `.replaceAll()`, `.padStart()`, `.padEnd()`, `html.escape` or `html.template` may contain up to 1 MiB of UTF-8 text per call. Exceeding that limit stops the calculation. This does not limit total program memory.

A dotted call like `cart.total(2)` selects a built-in function or a helper in the same file. A field like `tea.price` reads a value without calling a function. Neither form fetches software or grants file or network access by itself. Only an import with a `rust:` path adds a Rust crate.

## Compact grammar

[Core syntax v2](https://github.com/blastoinc/blasto/tree/main/verification/syntax) checks working programs and expected errors. The [downloadable grammar](#compact-grammar) uses EBNF. Quoted tokens are literal. Brackets mark optional parts and braces mark repetition. Use `break` and `continue` only inside a loop.

```text
file    = { import } (entry | library)
import  = "import" "{" name { "," name } [ "," ] "}" "from" (local_path | library_path | rust_path) ";"
        | "import" "*" "as" name "from" rust_path ";"
local_path = ? double-quoted relative path starting with ./ and ending in .blasto ?
library_path = ? "blasto:http", "blasto:sql", "blasto:postgres", "blasto:mysql", "blasto:mongodb", "blasto:redis", "blasto:memcached", "blasto:kafka", "blasto:rabbitmq", "blasto:sqs", "blasto:aws", "blasto:gcp", "blasto:azure", "blasto:digitalocean", "blasto:cloudflare", "blasto:bunny", "blasto:dropbox", "blasto:gdrive", "blasto:gmail", "blasto:gdocs", "blasto:gsheets", "blasto:gslides", "blasto:gcalendar", "blasto:gcontacts", "blasto:outlook", "blasto:onedrive", "blasto:teams", "blasto:mscalendar", "blasto:imap", "blasto:smtp", "blasto:fastmail", "blasto:shopify", "blasto:woocommerce", "blasto:square", "blasto:paypal", "blasto:amazon", "blasto:x", "blasto:meta", "blasto:linkedin", "blasto:youtube", "blasto:tiktok", "blasto:reddit", "blasto:airtable", "blasto:asana", "blasto:jira", "blasto:clickup", "blasto:trello", "blasto:calendly", "blasto:docusign", "blasto:supabase", "blasto:firebase", "blasto:auth0", "blasto:clerk", "blasto:s3", "blasto:r2", "blasto:datadog", "blasto:sentry", "blasto:pagerduty", "blasto:appstore", "blasto:apns", "blasto:applepay", "blasto:cloudkit", "blasto:quickbooks", "blasto:xero", "blasto:plaid", "blasto:coinbase", "blasto:zendesk", "blasto:intercom", "blasto:freshdesk", "blasto:shippo", "blasto:easypost", "blasto:ups", "blasto:fedex", "blasto:usps", "blasto:mux", "blasto:cloudinary", "blasto:elevenlabs", "blasto:spotify", "blasto:figma", "blasto:gmaps", "blasto:mapbox", "blasto:openweather", "blasto:stripe", "blasto:slack", "blasto:twilio", "blasto:sendgrid", "blasto:resend", "blasto:discord", "blasto:openai", "blasto:anthropic", "blasto:xai", "blasto:github", "blasto:linear", "blasto:notion", "blasto:hubspot", "blasto:salesforce", "blasto:fs", "blasto:path", "blasto:env", "blasto:time", "blasto:json", "blasto:regex", "blasto:url", "blasto:compress", "blasto:process", "blasto:sync", "blasto:crypto", "blasto:csv", "blasto:yaml", "blasto:toml" ?

rust_path = ? double-quoted rust:crate, rust:crate@version, either one with ?features=a,b or rust:dylib:library ?
rust_code = ? safe Rust with balanced braces, not counting braces in Rust strings, characters and comments ?
rust_block = "rust" "{" rust_code "}"
entry   = { interface | enum | helper | test | rust_block [ ";" ] } main { interface | enum | helper | test | rust_block [ ";" ] }
library = { rust_block [ ";" ] } (interface | enum | calculation) { interface | enum | calculation | rust_block [ ";" ] }
name    = (letter | "_") { letter | digit | "_" }
letter  = uppercase | ? ASCII lowercase letter ?
uppercase = ? ASCII uppercase letter ?
digit   = ? ASCII decimal digit ?
decimal = digit { digit }
float   = decimal "." decimal [ exponent ] | decimal exponent
exponent = ("e" | "E") [ "-" | "+" ] decimal
string  = ? single or double quoted string ?
template = ? backtick string with optional interpolation ?
interface = [ "export" ] "interface" interface_name [ type_params ] "{" field_type { separator field_type } [ separator ] "}"
separator = ";" | ","
interface_name = uppercase { letter | digit | "_" }
field_type = name ":" type
enum    = [ "export" ] "enum" enum_name "{" variant { "," variant } [ "," ] "}"
enum_name = interface_name
variant = interface_name [ "(" payload { "," payload } [ "," ] ")" ]
payload = name ":" type
type_params = "<" type_param { "," type_param } ">"
type_param = interface_name
type_args = "<" type { "," type } ">"
field   = name [ ":" expr ]
object  = "{" field { "," field } [ "," ] "}"
main    = "function" "main" "(" [ input { "," input } ] ")" ":" "void" block
input   = name ":" scalar | "@stdin" name ":" "string"
route   = "@GET" "(" string [ "," string [ "," limits ] ] ")"
limits  = lower [ "&&" upper ] | upper [ "&&" lower ]
lower   = name ">=" decimal
upper   = name "<=" decimal
helper  = [ route ] calculation | signature ":" "void" block
calculation = [ "export" ] signature ":" (item | collection) block
signature = "function" helper_name [ type_params ] "(" [ param { "," param } ] ")"
helper_name = name [ "." name ]
param   = name ":" type
type    = (item | collection) { "[" "]" }
item    = scalar | "bytes" | interface_name [ type_args ] | enum_name | type_param
collection = "Map" "<" key "," type ">" | "Set" "<" key ">"
key     = integer_type | "string" | "boolean" | type_param
scalar  = integer_type | "string" | "boolean" | "float" | "f64"
integer_type = "u8" | "u16" | "u32" | "u64" | "i8" | "i16" | "i32" | "i64"
conversion = integer_type | "checked_u8" | "checked_u16" | "checked_u32" | "checked_u64"
           | "checked_i8" | "checked_i16" | "checked_i32" | "checked_i64" | "float" | "f64"
block   = "{" { statement } "}"
statement = binding ";" | action | rust_block [ ";" ]
action  = (assign | call | print | fail | "break" | "continue" | "return" [ expr ]) ";"
        | branch | loop | match_steps
body    = block | action | rust_block [ ";" ]
binding = declaration name [ ":" type ] "=" expr | json_guard
declaration = "const" | "let"
assign  = update | name "[" expr "]" "=" expr
update  = name ("=" | "+=" | "-=" | "*=" | "/=" | "%=") expr
        | name step | step name
step    = "++" | "--"
branch  = "if" "(" expr ")" body [ "else" body ]
        | "if" "(" guard ")" body "else" body
        | "if" "(" json_guard ")" body "else" limit_name block
        | "if" "(" declaration name [ ":" item ] "=" bytes_call ")" body "else" limit_name block
json_guard = declaration name ":" type "=" "JSON.parse" "(" expr ")"
limit_name = "(" "const" name ")"
guard   = declaration name "=" (lookup | conversion "(" expr ")")
        | declaration name ":" "string" "[" "]" "=" chain "." "split" "(" expr [ "," ] ")"
        | declaration name [ ":" item ] "=" bytes_call
        | json_guard
        | name "." ("tryPush" | "trySet" | "tryRemove") args
loop    = "for" "(" (declaration name "of" expr | counted) ")" body
        | "for" "(" declaration "[" name "," name "]" "of" expr ")" body
        | "while" "(" expr ")" body
match_steps = "match" "(" expr ")" "{" pattern "=>" block { [ "," ] pattern "=>" block } [ "," ] "}"
match_value = "match" "(" expr ")" "{" pattern "=>" expr { "," pattern "=>" expr } [ "," ] "}"
pattern = "_" | choice { "|" choice }
choice  = enum_name "." interface_name [ "(" name { "," name } [ "," ] ")" ] | [ "-" ] decimal | string | "true" | "false"
counted = "let" name [ ":" integer_type ] "=" expr ";" expr ";" update
fail    = "fail" "(" string ")"
print   = "console.log" "(" expr { "," expr } ")"
test    = "test" "(" side "===" expr ")" ";" | range_test
range_test = "test.each" "(" decimal "," decimal "," name "=>" helper_name "(" value { "," value } ")" "===" value ")" ";"
value   = name | decimal | "true" | "false" | string
side    = side_and { "||" side_and } | lookup "??" side_cmp
side_and = side_cmp { "&&" side_cmp }
side_cmp = sum [ other sum ]
expr    = condition [ "?" expr ":" expr ]
condition = and { "||" and } | fallback
fallback = lookup "??" compare
lookup  = chain ("[" expr "]" | "." "charAt" "(" expr ")" | "." "at" "(" expr [ "," ] ")" | "." ("find" | "findLast") "(" callback [ "," ] ")" | "." "indexOf" "(" expr [ "," ] ")" | "." "get" "(" expr [ "," ] ")") | ("float" | "f64") "(" expr ")" | bytes_call
bytes_call = "Bytes" "." ("toString" | "fromHex" | "fromBase64" | "fromBase64Url") args
and     = compare { "&&" compare }
compare = sum [ ("===" | other) sum ]
other   = "!==" | "<=" | ">=" | "<" | ">"
sum     = product { ("+" | "-") product }
product = atom { ("*" | "/" | "%") atom }
atom    = ("-" | "!") atom | chain
chain   = primary { "[" expr "]" | "." member }
member  = name | ordinary_method args | "toString" "(" ")"
        | "slice" "(" expr "," expr [ "," ] ")"
        | ("map" | "filter" | "some" | "every" | "any" | "all" | "flatMap" | "sortBy") "(" callback [ "," ] ")"
        | "zip" "(" expr [ "," reducer ] [ "," ] ")"
        | "parallelMap" "(" callback "," ("2" | "3" | "4" | "5" | "6" | "7" | "8") [ "," ] ")"
        | "reduce" "(" reducer "," expr [ "," ] ")"
ordinary_method = ? method name other than at, slice, toString or an array callback method ?
args    = "(" [ expr { "," expr } [ "," ] ] ")"
callback = helper_name | arrow
reducer = helper_name | "(" arrow_item "," arrow_item ")" "=>" arrow_body
arrow   = (name | "(" arrow_item ")") "=>" arrow_body
arrow_item = name [ ":" item ]
arrow_body = expr | "{" "return" expr [ ";" ] "}"
list    = "[" [ expr { "," expr } [ "," ] ] "]"
call    = helper_name [ type_args ] args
new     = "new" ("Map" [ "<" key "," type ">" ] "(" ")" | "Set" [ "<" key ">" ] "(" [ expr ] ")")
primary = decimal | float | string | template | "true" | "false" | name | list | "(" expr ")"
        | object | call | conversion "(" expr ")" | new | match_value | enum_name "." interface_name [ args ]
        | rust_block | "rust" "(" item ")" "{" rust_code "}"
```

The compiler also checks types, scope and limits. A name in a test range must be the range variable. Only the entry file has a `main`. Use a typed list binding for `.split()`. Give `JSON.parse` a list type or, in the source preview after 0.5.0, an interface for one object. A guarded read or update needs a final `else`. Use `??` immediately after an index, `.at()`, `.charAt()`, `.indexOf()`, `.find()` or `.findLast()`. The grammar includes the source previews in [more kinds of values](types.md), and `at` and `slice` on lists, `some`, `every`, `find`, `findLast`, `toString`, `import`, `export` and lower limits on GET inputs. A counted loop updates its own counter. Route names and response fields need double quotes.

## Diagnostics and limits

Read the exit status and JSON from `check`. Success returns `{"ok":true}`. For errors, `line` and `column` start at one. An unknown location is `null`. The [compiler error guide](../ERROR_HELP.md#reading-json) explains how to read locations and suggested edits.

The parser limits each expression to 256 atoms and 64 nesting levels. Split complex expressions with `const`. Use checked conversions for numbers and `console.log` for output. The argument to `html.template` must be a string literal. Only this function fills in placeholders. Only the [generation command](generation.md) accepts a missing `?body` expression. Floats need a [source build after 0.6.0](types.md#use-numbers-with-a-fraction).
