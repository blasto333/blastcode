# Standard library

**Source preview.** A Blasto program can work out the price of a meal by itself. To read today's menu from a web service, it needs help from outside. The standard library gives it that help in small modules.

These modules are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Import what you need

Put the import at the top of the file. Name each function you want.

```text
import { get, post } from "blasto:http";
```

The path starts with `blasto:`. The module comes with the compiler, so there is no package to install by hand. Each file imports the names it uses.

## Choose a module

| Module | What it does |
| --- | --- |
| [`blasto:http`](http.md) | Sends requests to web services and returns the reply as text. |

This is the only module today. An unknown name stops the check and lists the choices.

```text
unknown standard library module `blasto:web`. Choose from `blasto:http`
```

## Handle a failure

A call to the outside can fail. The service may be down, or the address may be wrong. Every module gives you the same three choices.

- **Stop.** Use the call by itself. If it fails, the program stops and prints the reason and the line.
- **Use a backup.** Write `get(url) ?? "closed"` to use other text when the call fails.
- **Decide.** Write `if (const page = get(url)) { ... } else (const reason) { ... }`. The first block gets the reply. The second gets the reason as text.

## Keep secrets out of the code

Never write a password or key in a `.blasto` file. Save it in an environment variable. That is a named value your computer or host keeps for the program. Give Blasto only the name.

```text
get(url, { bearerEnv: "MENU_TOKEN" })
```

The program reads the value of `MENU_TOKEN` when it runs. The compiler rejects text that does not look like a variable name. The error does not repeat what you typed. This check cannot spot every secret, so review your code before you share it.

## Where modules work

| Build | `blasto:http` |
| --- | --- |
| `run`, `build` and `build --emit=rust` | Yes |
| `serve` and `build --emit=server` | Yes |
| `build --emit=worker` | Yes |
| `check` and `doc` | Yes. They never send a request. |
| `test` | Every call fails with `the network is off in tests`. |
| `--emit=browser`, `--emit=cgi`, `--emit=asm` and `--target` | No. The compiler stops and points to the call. |

Tests stay offline so they give the same answer each time. Use a backup or an `else` block to test what your program does when a service is down.

## Before the first build

A native program that calls a module uses [Cargo](https://doc.rust-lang.org/cargo/), Rust's build tool. Cargo downloads the Rust packages that the module needs. The first build needs a network connection and can take a few minutes.

- Build once with `build`, then start the finished program. `run` builds again each time.
- Cargo picks the newest matching versions of these packages. Two builds on different days can use different versions.
- The offline SDK cannot download packages, so it cannot build these native programs. It can still build a Worker.
- A program that calls no module builds as before and downloads nothing.

## Add a module

This part is for people who work on the compiler. Each module is one table in `src/stdlib/`. It lists the functions, their inputs, the options and the code for each kind of build. Copy the shape of `src/stdlib/http.rs`, then add the table to `MODULES` in `src/stdlib/mod.rs`. Imports, error messages, target checks, Cargo files and Workers read that list.
