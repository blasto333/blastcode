## Writing Blasto in one file

Use TypeScript-style syntax in a `.blasto` file. Finish the whole program. Give `main` the requested input names and types, in order. Blasto reads them from the command line. No imports or argument parsing are needed.

With inputs `Sam 2`, print two lines.

```blasto
function next(n: u32): u32 {
    return n + 1;
}

test(next(5) === 6);

function main(name: string, number: u32): void {
    console.log(name);
    console.log(next(number));
}
```

```output
Sam
3
```

- With no arguments, use `function main(): void { console.log("Ready"); }`. Each `console.log` adds a newline. To print a label and value together, write `console.log("Stop ", number);`.
- Use `const price = 3;` or `const price: u32 = 3;`. Use `let` for counters. Integer math is checked and division drops the fractional part. Use `u32` for counts and `i64` for signed numbers. Use `boolean` for true or false and `string` for text.
- For a choice, write `a < b ? "Low" : "High"`. Compare with `===` or `!==`. Use `if (ready) { return 1; }` for an early return.
- Use `const names = ["Sam", "Jo"];` and `for (const name of names) { console.log(name); }`. To get positions, use `for (let i = 0; i < names.length; i++) { console.log(i); }`.
- Handle a missing item with `if (const name = names[i]) { console.log(name); } else { console.log("None"); }`. Direct access stops on a missing item.
- Source preview after 0.5.0 only. Check `doc --builtins` for `array.some`, `array.every`, `array.find`, `array.findLast`, `array.at`, `array.slice` and `scalar.toString`. Use `names.find(n => n.startsWith("J")) ?? "Guest"` or an `if` binding with `else`.
- In the source preview, `names.at(-1) ?? "Empty"` gives the last name or "Empty" for an empty list. Use an `i64` position and handle a miss with `??` or an `if` binding with `else`.
- In the source preview, `names.slice(0, 2)` copies up to two names. Give two `u32` positions. Stop before the second position.
- In the source preview, `names.findLast(n => n.startsWith("J")) ?? "Guest"` picks the last name starting with J. Handle a miss with `??` or an `if` binding with `else`.
- Declare `interface Book { title: string; pages: u32; }` before `const book: Book = { title: "Sky", pages: 8 };`. Read `book.title`.
- Call `name.trim()`, `name.toUpperCase()`, `name.includes("Sam")` and `JSON.stringify(values)`. Check a conversion with `if (const n = u32(text.trim())) { console.log(n); } else { console.log("Invalid"); }`.
- Source preview after 0.6.0 only. Write `2.5` for a `float` and `float(count)` to convert. Use `new Map<string, u32>()` with `.set(key, value)` and `.get(key) ?? 0`, or `new Set<string>()` with `.add(value)` and `.has(value)`. Declare `enum Order { Tea, Cake(slices: u32) }` and handle every case with `match (order) { Order.Tea => 3, Order.Cake(n) => n * 4 }`. Numbers and text need a final `_` arm. See [more kinds of values](types.md).
- Source preview after 0.6.0 only. An interface field can hold another interface, a list or a map, as in `interface Order { customer: Customer; items: Item[]; }`. Read `order.customer.name` and `order.items[0].name`. Inner values are copies, so replace the whole row to change one. `names.sort()`, `.sortBy(item => item.price)`, `.reverse()`, `.unique()`, `.chunk(2)`, `.zip(others, (a, b) => ...)` and `.flatMap(...)` give a new list. `text.indexOf("a") ?? 0` needs a fallback.
- Use `blasto check main.blasto --json` to check the program and `blasto test main.blasto` to check the answers.
- Source preview after 0.5.0 only. For one JSON object, declare an interface and use `const book: Book = JSON.parse(text);`. For a list use `Book[]`. Use an `if` binding with `else` to handle invalid input.
- Source preview after 0.5.0 only. Use an arrow or a helper defined or imported in this file, as in `guests.map(cleanName).filter(hasName)`. For `prices.reduce(add, 0)`, define `add(total: u32, price: u32): u32` with the total first.
- Native CLI source preview only. `items.parallelMap(double, 2)` keeps input order. Write a worker count from 2 to 8. Use `.map(double)` for portable programs.
- In the source preview, place `export function` after `@GET("/price", "price", item >= 1 && item <= 3)` to share a [bounded route](web.md#limit-a-get-input) with the browser. Use only exported helpers and interfaces. Keep secrets on the server.
- To [share a calculation across files](syntax.md#import-a-local-calculation) in the source preview, start with `import { Order, subtotal } from "./prices.blasto";`. Export both names in the library. Keep `main`, tests, routes and printing in the entry file.
