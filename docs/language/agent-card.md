## Writing Blasto in one file

Blasto has its own syntax. Write exactly one `fn main`. Its typed parameters ARE the command-line arguments in order. Blasto reads them automatically. Use one `print` for each output line. In 0.4.0, `print(value)` takes one value. In the source preview after 0.4.0, `print("Seat ", n)` writes both parts on the same line. Include spaces inside quotes. Use `;` between statements. A helper returns its last expression without a semicolon. Call it from `main`. Put any `test` lines outside functions. Always finish the program.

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

- `print("Stop ", number)` writes the text and number together, then a newline. Two calls to `print` produce two lines.
- Use `let price = 3;` for an inferred type or `let price: u32 = 3;` to check a specific type. Use `str` for text. Call `text.trim(name)` to trim it.
- `let mut n = 0;` then `n = n + 1;`. Loop with `for i in 0..end { n = n + 1; }`. The end is excluded. Use `1..=3` for 1, 2 and 3 in `for` and `test for`.
- `let names = ["A", "B"];` then `for name in names { print(name); }`. Use `len(names)` and `if let name = names[i] { print(name); } else { print("None"); }`.
- `record Book { title: str, pages: u32 }` then `let b = Book(title: "Sky", pages: 8);` and `print(b.title)`.
- Call `text.trim(s)`, `text.upper(s)`, `text.bytes(s)` or `json.encode(values)`. Guard a checked integer conversion with `if let small = u8(n) { print(small); } else { print("Too big"); }`.
- Read decimal text with `if let n = u32(text.trim(s)) { print(n); } else { print("Invalid"); }`. Use `i32` for signed 32-bit values.
- A complete file contains only Blasto declarations and code. Check it with `blasto check main.blasto --json` and run its tests with `blasto test main.blasto`.
