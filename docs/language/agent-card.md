## Writing Blasto in one file

Blasto has its own syntax. Write exactly one `fn main`. Its typed parameters ARE the command-line arguments in order. Blasto reads them automatically. `print(value)` prints one value followed by a newline. Use `;` between statements. A helper returns its last expression without a semicolon. Put `test` lines outside functions.

With arguments `Sam 2` this program prints two lines.

```blasto
fn next(n: u32) -> u32 !pure {
    n + 1
}

test next(5) == 6

fn main(name: str, number: u32) {
    print(name);
    print(next(number))
}
```

```output
Sam
3
```

With no arguments use `fn main() { print("Ready") }`. Use `str` for text and `bool` for true or false. Use `u32` for counts and `i64` for signed numbers. Use `if a < b { "Low" } else { "High" }` as a value. Only `main` can print. Avoid Rust macros, `::`, `use`, `return`, `+=` and manual argument parsing.

In the development checkout after 0.4.0, use these forms.

- `print("Stop ", number)` writes the text and number together, then a newline. Spaces go inside the quotes.
- `let mut n = 0;` then `n = n + 1;`. Loop with `for i in 0..end { n = n + 1; }`. The end is excluded. Use `1..=3` for 1, 2 and 3 in `for` and `test for`.
- `let names = ["A", "B"];` then `for name in names { print(name); }`. Use `len(names)` and `if let name = names[i] { print(name); } else { print("None"); }`.
- `record Book { title: str, pages: u32 }` then `let b = Book(title: "Sky", pages: 8);` and `print(b.title)`.
- Call `text.trim(s)`, `text.upper(s)`, `text.bytes(s)` or `json.encode(values)`. Guard a checked integer conversion with `if let small = u8(n) { print(small); } else { print("Too big"); }`.
- Read decimal text with `if let n = u32(text.trim(s)) { print(n); } else { print("Invalid"); }`. Use `i32` for signed 32-bit values. Use one `print` per line.
- A complete file contains only Blasto declarations and code. Check it with `blasto check main.blasto --json` and run its tests with `blasto test main.blasto`.
