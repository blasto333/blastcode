# Blasto

A tour guide rides free but still needs a seat on the bus. Use Blasto to write that rule as a test and run it whenever you change the booking app. Blasto is a programming language that compiles to native code or WebAssembly. A finished program can run without an AI service.

**Blasto 0.7.0** uses TypeScript-style syntax in `.blasto` files and compiles through safe Rust. The 0.4.0 compiler cannot run these examples. If you use 0.4.0, see the [matching examples](https://github.com/blastoinc/blasto/tree/v0.4.0/examples).

[Watch the Blasto vision in 32 seconds](https://blasto.dev/#film) · [Try Blasto in your browser](https://blasto.dev/#examples) · [Language guide](https://blasto.dev/blasto/guide/) · [For coding agents](https://blasto.dev/llms.txt)

**Source preview after 0.5.0.** The same executable includes [Blasto Spec](https://github.com/blastoinc/blasto/tree/main/spec). Check for `blasto spec --help` in a newer build. Once built, the checker validates rules and saved results offline without Rust, Node.js or a model. A newer source build can also answer `blasto spec ask` from those files offline.

## Install with Cargo

Install [Rust](https://rustup.rs/) 1.88 or later and your [system build tools](https://github.com/blastoinc/blasto#choose-your-development-tools), including a C11 compiler. Cargo downloads the locked dependencies during installation. Keep Rust and the linker installed to compile your programs.

Check the available versions on [crates.io](https://crates.io/crates/blasto/versions). If you need a local build, see the [source instructions](https://github.com/blastoinc/blasto#install-from-source).

```sh
cargo install blasto --version '=0.7.0' --locked
blasto --version
blasto doctor
```

## Count seats

Three guests buy tickets. Count the guide as one member of `staff` so the bus has room for all four people. Save this as `seats.blasto`.

```blasto
function seats(guests: u32, staff: u32): u32 {
    return guests + staff;
}

test(seats(3, 1) === 4);

function main(): void {
    console.log(seats(3, 1));
}
```

```output
4
```

Run `blasto seats.blasto`. Then try `blasto test seats.blasto --coverage`. The report shows that the test called `seats`.

A program that adds one seat to every booking would pass this test. What if two guides travel with four guests? Add `test(seats(4, 2) === 6);` below the first test and run the tests again. Both should pass. These commands work without a model.

## Windows x64

Check [GitHub Releases](https://github.com/blastoinc/blasto/releases) for the signed 0.7.0 MSI. If you prefer WinGet, check `winget show --id BlastoInc.Blasto --exact --source winget` first. Once the catalog lists 0.7.0, run this command in PowerShell.

```powershell
winget install --id BlastoInc.Blasto --exact --source winget --version 0.7.0
```

Open a new terminal and run `blasto doctor`. For native builds install Rust, MSVC C++ build tools and the Windows SDK.

[All installation options](https://blasto.dev/#install) · [GitHub](https://github.com/blastoinc/blasto) · [Report a problem](https://github.com/blastoinc/blasto/issues) · [MIT license](https://github.com/blastoinc/blasto/blob/main/LICENSE)
