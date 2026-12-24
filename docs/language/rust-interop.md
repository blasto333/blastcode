# Use Rust with Blasto

**Source preview.** Blasto turns your program into Rust, a fast language with a large library of free code. So you can use that code too. Turn a cake name into a web address with a ready-made package, or write a few lines of Rust right inside your Blasto file.

These features are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Write a little Rust

Put Rust between `rust {` and `}`. This program counts the drinks in an order. It prints `2 teas`.

```blasto
function teas(order: string): u32 {
    return rust(u32) {
        order.split(' ').filter(|word| *word == "tea").count() as u32
    };
}

test(teas("tea cake tea") === 2);

function main(): void {
    console.log(teas("tea cake tea"), " teas");
}
```

```output
2 teas
```

The block can use `order` by name. The `u32` in `rust(u32)` says which type comes back. The last line of the block is the answer, so it has no semicolon.

Blocks work with `run`, `check`, `test` and `build`. They need no download.

## Choose where the Rust goes

**As a value.** Write `rust(type) { ... }` anywhere you can write a value. The type can be `string`, `boolean`, an integer type such as `u32`, `float`, `bytes`, an enum or an interface. You can leave the type out, as in `const n = rust { 2u32 + 3 };`, when the Rust code makes it clear.

**As a step.** Write `rust { ... }` on its own line inside a function. A semicolon after it is optional. This program prints each name on its own line.

```blasto
function main(): void {
    const names: string[] = ["Tea", "Cake"];
    rust {
        for name in names {
            println!("{name}");
        }
    }
}
```

```output
Tea
Cake
```

**At the top of the file.** Write `rust { ... }` outside a function to add Rust functions, types and `use` lines. Every Rust block in the program can use them.

```blasto
rust {
    fn initials(name: &str) -> String {
        name.split(' ').filter_map(|part| part.chars().next()).collect()
    }
}

function badge(name: string): string {
    return rust(string) { initials(&name) };
}

test(badge("Ada Lovelace") === "AL");

function main(): void {
    console.log(badge("Ada Lovelace"));
}
```

```output
AL
```

## Pass values in and out

A block gets a copy of each Blasto value it names. Changing the copy does not change the original. To keep a new value, return it from the block.

| In Blasto | Inside the block |
| --- | --- |
| `string` | `String` |
| `boolean` | `bool` |
| `u8` to `u64` and `i8` to `i64` | The same type |
| `float` | `f64` |
| `bytes` | `Vec<u8>` |
| An array, such as `u32[]` | A slice, such as `&[u32]` |

- A `rust(string)` block must return a `String`. Add `.to_string()` to quoted text.
- Give a plain number a type before you use it in Rust, as in `const count: u32 = 3;`.
- For an interface, save the field first. Write `const price = drink.price;` and use `price` in the block.
- A block returns one value and cannot return an array, a map or a set.
- When a block returns a float, negative zero becomes zero. Infinity and NaN stop the program. These rules also apply when Rust infers the type.
- Other Rust values, such as a `HashMap`, must stay inside one block.
- Braces in Rust text and comments are safe. Blasto knows they do not end the block.

When Rust finds a mistake in a block, `check` points to the line in your `.blasto` file.

## Import a Rust crate

A crate is a package of Rust code that someone has shared. You can find crates on [crates.io](https://crates.io). Import one at the top of the file with a path that starts with `rust:`.

```text
import { slugify } from "rust:slug@0.1";

function main(): void {
    console.log(slugify("Hot Tea & Cake"));
}
```

`slugify` makes text safe for a web address. The program prints `hot-tea-cake`. Blasto asks Cargo, Rust's build tool, to download the crate and connect it.

You can also give the whole crate one name.

```text
import * as slug from "rust:slug@0.1";

function main(): void {
    console.log(slug.slugify("Hot Tea"));
}
```

| Path | What you get |
| --- | --- |
| `"rust:slug@0.1"` | A version that works like `0.1` |
| `"rust:slug@=0.1.6"` | Exactly version `0.1.6` |
| `"rust:slug"` | The newest version Cargo can use |
| `"rust:serde_json@1?features=preserve_order"` | A crate with an extra feature turned on. Separate several with commas. |

Name a version so a later release cannot surprise you. A crate name can use letters, digits, `-` and `_`. Anything else stops the check before Cargo starts. If two files import the same crate, use the same version in both.

### Call it from Blasto

A direct call can pass text, booleans, integers, arrays and, in builds after 0.6.0, floats and bytes. Text arrives as `&str`. The function can return those same single values or nothing. It can also return an `Option` or a `Result` that holds one of them.

A call that gives back no value or an error stops the program with the reason. You can handle it as you would with the [standard library](stdlib.md#handle-a-failure).

```text
const address = slugify(name) ?? "page";

if (const total = shop.readTotal(text)) {
    console.log(total);
} else (const reason) {
    console.log(reason);
}
```

Use a Rust block for everything else, such as a function that needs an owned `String` or returns its own type. This example puts saved text into a neat layout.

```text
import * as json from "rust:serde_json@1";

function tidy(saved: string): string {
    return rust(string) {
        match json::from_str::<json::Value>(&saved) {
            Ok(value) => format!("{value:#}"),
            Err(error) => error.to_string(),
        }
    };
}
```

## Link a library you already built

You may have a Rust library that is already built as a shared file. The program loads that file when it starts. This is called dynamic linking. Name the library after `rust:dylib:`.

```text
import { total } from "rust:dylib:prices";

function main(): void {
    console.log(total([2, 3]));
}
```

Build the library first. This command turns `prices.rs` into a shared library on Linux.

```sh
rustc --edition=2021 --crate-type=dylib -C prefer-dynamic prices.rs -o libprices.so
```

The file name is `libprices.dylib` on a Mac and `prices.dll` on Windows. Put the file beside your entry file, or tell Blasto where it is.

```sh
target/release/blasto run main.blasto --link-rust-dylib libraries/libprices.so
```

Repeat the flag to link more than one library. It works with `run`, `check`, `test`, `build`, `serve` and `doc`.

- Build the library and the program with the same version of Rust. Rust cannot mix versions here.
- Keep `-C prefer-dynamic` so both share one copy of Rust's own library.
- `run`, `test` and `serve` find the library for you. A program made with `build` still needs the library file and Rust's shared library when it starts. On Linux and a Mac it remembers where they were. On Windows, add their folders to `PATH`.
- Linking a library built in C needs a Rust crate that wraps it.

## Where Rust works

| Build | Rust blocks | Crates and prebuilt libraries |
| --- | --- | --- |
| `run`, `build` and `build --emit=rust` | Yes | Yes |
| `check`, `doc` and `test` | Yes | Yes |
| `serve` and `build --emit=server` | Yes | Yes |
| `build --emit=worker` | Yes, for calculations | No |
| `build --target` for Windows, macOS or Linux (source preview) | Yes | Crates only. Install the target and its linker first. |
| `--emit=cgi`, `--emit=asm` and other `--target` builds | Yes | No |
| `--emit=browser` | No | No |

Where the table says no, the compiler stops and points to the import or block. A Worker build also stops when a Rust block uses files, sockets, processes, threads or operating-system APIs such as `std::fs`, `std::net`, `std::process`, `std::thread` or `std::os`. Arithmetic, collections and string changes still work. The offline SDK cannot download crates or link prebuilt libraries.

`build --emit=rust` downloads nothing. The Rust file it writes lists each crate in a comment that starts with `// Cargo.toml:`.

## Stay safe

- **Read the Rust first.** Rust code can read files and use the network. Treat a file with Rust in it like any program you download.
- **Choose crates you trust.** Cargo downloads a crate the first time you use `check`, `run`, `build`, `test`, `serve` or `doc`. Some crates run their own setup code during that step.
- **Blocks must be safe Rust.** Blasto rejects the word `unsafe`, which turns off some of Rust's checks. A crate may still use it inside.
- **Tests call real crates.** Unlike `blasto:` modules, a crate is not switched off in `test`.
- **Repairs leave Rust alone.** `fix`, `generate` and `propose` do not edit a file that has Rust blocks or crates.

## Fix common problems

- **The first build is slow.** Cargo is downloading and building the crate. Build once with `build`, then start the finished program.
- **A name is defined twice.** Put the `use` line inside the block that needs it.
- **Strange type errors appear.** Do not name your own Rust type `Result`, `Option` or `String` at the top of the file. Blasto needs Rust's versions.
- **A test report cannot be read.** Do not print from a function that a test calls.
- **An array function rejects an imported name.** Wrap it in an arrow, as in `names.map(name => slugify(name))`.
