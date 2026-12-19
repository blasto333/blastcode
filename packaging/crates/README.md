# Blasto

Build fast apps and check AI suggestions before you keep them. Blasto is a programming language that compiles to native code or WebAssembly. A finished program can run without an AI service.

[Watch a fix in 24 seconds](https://blasto.dev/#film) · [Try Blasto in your browser](https://blasto.dev/#examples) · [Language guide](https://blasto.dev/docs/) · [For coding agents](https://blasto.dev/llms.txt)

## Install with Cargo

Install [Rust](https://rustup.rs/) 1.88 or later and your [system build tools](https://github.com/blasto333/blasto#choose-your-development-tools), including a C11 compiler. Cargo downloads the locked dependencies during installation. Keep Rust and the linker installed to compile your programs.

```sh
cargo install blasto --locked
blasto --version
blasto doctor
```

## Count seats

Three guests and a guide need four seats. Save this as `seats.blasto`.

```blasto
fn seats(guests: u32, staff: u32) -> u32 !pure {
    guests + staff
}

test seats(3, 1) == 4

fn main() {
    print(seats(3, 1))
}
```

```output
4
```

Run `blasto seats.blasto`. Then try `blasto test seats.blasto --coverage` in 0.4.0 or later. The report shows that the test called `seats`. What if there are no guests? Add `test seats(0, 1) == 1` and run the tests again. These commands work without a model.

## Windows x64

Get the signed MSI from the [latest GitHub release](https://github.com/blasto333/blasto/releases/latest). If you prefer WinGet, [check the listing status](https://github.com/microsoft/winget-pkgs/pull/511276). Once Blasto appears in the catalog, run this command in PowerShell.

```powershell
winget install --id Blasto333.Blasto --exact --source winget
```

Open a new terminal and run `blasto doctor`. For native builds install Rust, MSVC C++ build tools and the Windows SDK.

[All installation options](https://blasto.dev/#install) · [GitHub](https://github.com/blasto333/blasto) · [Report a problem](https://github.com/blasto333/blasto/issues) · [MIT license](https://github.com/blasto333/blasto/blob/main/LICENSE)
