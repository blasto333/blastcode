# More kinds of values

**Source preview.** These features come after 0.6.0 and are not in a published package. Build this checkout with `cargo build --release --locked` and use `target/release/blasto`.

Whole numbers, text, lists and interfaces cover most small programs. Reach for these six when you need an order with its customer and items, prices with a fraction, a count for each name, a choice between a few cases, raw data or one helper for many types.

| You want to | Use |
| --- | --- |
| Keep an order with its customer and items | [Records and lists inside each other](#put-records-and-lists-inside-each-other) |
| Work with 2.5 cups | [`float`](#use-numbers-with-a-fraction) |
| Count votes for each name | [`Map` and `Set`](#count-by-name-with-a-map) |
| Handle every kind of order | [`enum` and `match`](#handle-every-case-with-an-enum) |
| Write one helper for many types | [Type parameters](#write-one-helper-for-many-types) |
| Read or write raw data | [`bytes`](#work-with-bytes) |

## Put records and lists inside each other

An order has a customer, and the customer has an address. The order also has a list of items. Keep them together and read each part with a dot.

```blasto
interface Address { city: string; }
interface Customer { name: string; address: Address; }
interface Item { name: string; price: u32; }
interface Order { customer: Customer; items: Item[]; }

function total(order: Order): u32 {
    return order.items.reduce((sum, item) => sum + item.price, 0);
}

function main(): void {
    const order: Order = {
        customer: { name: "Sam", address: { city: "Lima" } },
        items: [{ name: "Tea", price: 4 }, { name: "Cake", price: 6 }],
    };
    console.log(order.customer.address.city);
    console.log(order.items[1].name);
    console.log(total(order));

    const saved = JSON.stringify(order);
    const again: Order = JSON.parse(saved);
    console.log(again === order);
}
```

```output
Lima
Cake
10
true
```

`JSON.stringify` keeps every level, and `JSON.parse` reads it back into the same types. The last line checks that nothing was lost.

A list can hold lists too. Write `string[][]` for rows of text.

```blasto
function main(): void {
    let seats: string[][] = [["Sam", "Jo"], ["Ada"]];
    seats.push(["Bo"]);
    seats[1] = ["Ada", "Lee"];
    console.log(seats[0][1]);
    for (const row of seats) {
        console.log(row.join(" and "));
    }
}
```

```output
Jo
Sam and Jo
Ada and Lee
Bo
```

- An interface field, a list item, a map value or a value in an enum can be a list, a map, a set, another interface or an enum. A map of lists is `Map<string, Item[]>`.
- **A value inside another one is a copy.** To change a row, copy it with `let row = seats[0];`, change `row` and put it back with `seats[0] = row;`. Interface fields stay read-only, so build a new object.
- A missing position still needs care. Write `seats[0][5] ?? "Free"` or use an `if` binding with `else`.
- If saved JSON is wrong, a plain `JSON.parse` stops and names the place, as in `items[1].price`. It does not repeat the value.
- Every list, map and set keeps its limit of 1,024 entries and 1 MiB of text. The text inside inner values counts too. For inner lists, maps and sets, each entry also counts as one byte.
- An interface cannot contain itself, even through a list. Types can go 16 levels deep.
- `===` compares every level.
- A helper can take a list and return an interface that holds one. It cannot return a bare list yet.

## Use numbers with a fraction

Two and a half cups of tea at $3 each cost $7.50.

```blasto
function cost(cups: float, price: float): float {
    return cups * price;
}

test(cost(2.5, 3.0) === 7.5);

function main(): void {
    console.log(cost(2.5, 3.0));
}
```

```output
7.5
```

Write a decimal point for a `float`, as in `3.0`. A plain `3` is a whole number, and Blasto never mixes the two. Use `float(count)` to turn a whole number into a float.

- `+`, `-`, `*`, `/` and `%` work on two floats. So do `<`, `===` and the other comparisons. `++` and `--` need a whole number.
- You can write `1.5e3` for 1500. `f64` is another name for `float`.
- `u32(2.0)` gives `2`, but `u32(2.5)` fails. Choose `Math.round`, `Math.floor`, `Math.ceil` or `Math.trunc` first, as in `u32(Math.round(2.5))`. A half rounds away from zero.
- `float("2.5")` reads text. Handle text that is not a number with `float(text) ?? 0.0` or an `if` binding with `else`.
- A float is always a real number. Dividing by zero or going past the largest float stops the program, so `NaN` and infinity never appear.
- Floats store most fractions approximately, so `0.1 + 0.2` prints `0.30000000000000004`. **Keep money in whole cents** with an integer type.

A float works in `main` inputs, helpers, lists, interfaces, tests and JSON. A route cannot take or return one.

## Count by name with a Map

A `Map` stores a value for each key. This program counts the votes for each snack.

```blasto
function count(votes: string[]): Map<string, u32> {
    const totals = new Map<string, u32>();
    for (const name of votes) {
        totals.set(name, (totals.get(name) ?? 0) + 1);
    }
    return totals;
}

function main(): void {
    const totals = count(["Tea", "Cake", "Tea"]);
    for (const [name, votes] of totals) {
        console.log(name, " ", votes);
    }
}
```

```output
Cake 1
Tea 2
```

A key might be missing, so `.get()` needs a fallback after `??` or an `if` binding with `else`. A stored `0` is a real value and is kept.

A `Set` keeps one of each value. Two guests with the same name count once here.

```blasto
function main(): void {
    const guests = new Set<string>();
    guests.add("Sam");
    guests.add("Jo");
    guests.add("Sam");
    console.log(guests.size);
    console.log(guests.values().join(", "));
}
```

```output
2
Jo, Sam
```

| Call | What it does |
| --- | --- |
| `map.set(key, value)` or `set.add(value)` | Add an entry. Setting an existing key replaces its value. |
| `map.get(key) ?? fallback` | Read a value. |
| `.has(key)` | Check whether it is there. |
| `.delete(key)` | Remove it. The answer is `true` if it was there. |
| `.size` or `.length` | Count the entries. |
| `map.keys()`, `map.values()` or `set.values()` | Copy them into a list. |

- **The order is sorted by key**, not the order you added them. JavaScript keeps the order you added them.
- A key or a set value is a string, a boolean or a whole number. A map value can be [any type](#put-records-and-lists-inside-each-other).
- Each one holds up to 1,024 entries and 1 MiB of text.
- A helper can take a map or a set and return one. It cannot change its input. Copy it first with `let copy = totals;`.
- `new Set<string>(names)` starts a set from a list. A map starts empty.
- `JSON.stringify` writes a map as an object and a set as a list. `JSON.parse` reads them back when you name the type, as in `const totals: Map<string, u32> = JSON.parse(text);`.

## Handle every case with an enum

An `enum` lists the choices. `match` picks an answer for each one. Here an order is a tea, a cake with a number of slices, or nothing.

```blasto
enum Order { Tea, Cake(slices: u32), Nothing }

function price(order: Order): u32 {
    return match (order) {
        Order.Tea => 3,
        Order.Cake(slices) => slices * 4,
        Order.Nothing => 0,
    };
}

test(price(Order.Tea) === 3);

function main(): void {
    console.log(price(Order.Cake(2)));
}
```

```output
8
```

Leave out `Order.Nothing` and the program does not compile. Blasto says `` this match does not handle `Order.Nothing` ``. When you add a choice later, the compiler shows you each `match` to update.

- A choice can hold values. Name each one and give it a type. Make one with `Order.Cake(2)` and read it with a name in the pattern. Write `_` to skip a value.
- A final `_` handles everything else.
- `match` also works on whole numbers, text and booleans. Numbers and text always need a final `_`. Join patterns with `|`, as in `1 | 2 => "few"`.
- Separate the answers with commas. All of them need the same type, and an answer cannot be a list.
- Compare two enums with `===`.
- In JSON, a choice without values is text, as in `"Tea"`. One with values is an object, as in `{"Cake":{"slices":2}}`.

To run steps instead of choosing a value, use `match` as a statement and put each arm in braces.

```blasto
function main(): void {
    const guests = 2;
    match (guests) {
        0 => { console.log("Closed"); }
        1 | 2 => { console.log("One table"); }
        _ => { console.log("More tables"); }
    }
}
```

```output
One table
```

A program can have up to 32 enums with 32 choices each. An enum cannot contain itself.

## Write one helper for many types

A type parameter stands for a type you choose later. `last` works on a list of names and on a list of numbers.

```blasto
function last<T>(items: T[], other: T): T {
    return items.at(-1) ?? other;
}

function main(): void {
    console.log(last(["Sam", "Jo"], "Nobody"));
    console.log(last([3, 5], 0));
}
```

```output
Jo
5
```

Blasto works out the type from the inputs. You can also write it, as in `last<string>(names, "Nobody")`.

An interface can have type parameters too. Always write its types when you use it.

```blasto
interface Box<T> { label: string; value: T; }

function open<T>(box: Box<T>): T {
    return box.value;
}

function main(): void {
    const box: Box<u32> = { label: "Eggs", value: 12 };
    console.log(open(box));
}
```

```output
12
```

- Inside the helper you can copy a `T`, store it, compare it with `===` and write it as JSON. You cannot add two of them, since `T` might be a boolean.
- Start each type parameter with an uppercase letter and use it in an input or the result. You can have up to eight, as in `<A, B>`.
- Use `T[]` for a list of `T`. A list, a map or a set can also take the place of `T`, as in `Box<string[]>`.
- `main`, routes and enums cannot have type parameters.

## Work with bytes

`bytes` holds raw data. Each byte is a number from 0 to 255. The word `Café` has four letters and five bytes.

```blasto
function main(): void {
    const word = Bytes.fromString("Café");
    console.log(word.length);
    console.log(word[0]);
    console.log(Bytes.toHex(word));
}
```

```output
5
67
436166c3a9
```

| Call | Result |
| --- | --- |
| `Bytes.fromString(text)` and `Bytes.toString(data)` | Text to bytes and back. |
| `Bytes.from([72, 105])` | Bytes from a list of `u8` numbers. |
| `Bytes.toHex(data)` and `Bytes.fromHex(text)` | Hex digits. |
| `Bytes.toBase64(data)` and `Bytes.fromBase64(text)` | Standard base64 with `=` at the end. |
| `Bytes.toBase64Url(data)` and `Bytes.fromBase64Url(text)` | Web-safe base64 without `=`. |

`Bytes.toString` and the three calls that read text can fail. Add a fallback after `??` or read the reason in `else`.

```blasto
function main(): void {
    if (const data: bytes = Bytes.fromHex("tea")) {
        console.log(data.length);
    } else (const reason) {
        console.log(reason);
    }
}
```

```output
the text is not valid hex
```

- Read one byte with `data[0]`, copy some with `data.slice(0, 2)`, join with `+` and compare with `===`. A `for...of` loop gives each byte as a `u8`.
- In JSON, bytes are base64 text.
- Joined or encoded data can hold up to 1 MiB.
- `main` cannot take bytes. Pass hex or base64 text and decode it.

To hash or encrypt text, use [`blasto:crypto`](crypto.md).

## Names you already use

`float`, `f64`, `bytes`, `enum`, `match` and `new` are not reserved. A helper named `float` keeps working and takes the place of the conversion. `Bytes` is reserved before a dot, like `Math` and `JSON`.

Repair tools such as `blasto fix` cannot edit files that use these features yet.
