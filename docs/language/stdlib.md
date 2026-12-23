# Standard library

**Source preview.** A Blasto program can work out the price of a meal by itself. To read today's menu from a web service or a database, it needs help from outside. The standard library gives it that help in small modules.

These modules are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Import what you need

Put the import at the top of the file. Name each function you want.

```text
import { get, post } from "blasto:http";
```

The path starts with `blasto:`. The module comes with the compiler, so there is no package to install by hand. Each file imports the names it uses. Some modules share a name, such as `get`, `getSecret` or `apiGet`. Import those in separate files.

## Choose a module

| Module | What it does | Native programs and servers | Cloudflare Workers |
| --- | --- | --- | --- |
| [`blasto:http`](http.md) | Sends requests to web services and returns the reply as text. | `reqwest` | Cloudflare's `fetch` |
| [`blasto:sql`](sql.md) | Reads and changes rows in a SQL database. | `sqlx` with PostgreSQL, MySQL or SQLite | A Cloudflare D1 binding |
| [`blasto:mongodb`](mongodb.md) | Reads and changes documents in MongoDB. | `mongodb`, the official driver | Not supported |
| [`blasto:redis`](redis.md) | Saves small pieces of text under a name and counts things. | `redis` | A Cloudflare Workers KV binding, without counting |
| [`blasto:memcached`](memcached.md) | Keeps text for a short time so you can reuse it. | `memcache` | Not supported |
| [`blasto:aws`](aws.md) | Saves files in S3, sends messages with SQS and reads secrets on AWS. | The official AWS SDK for Rust | Not supported |
| [`blasto:gcp`](gcp.md) | Saves files, sends messages and reads secrets on Google Cloud. | The official Google Cloud libraries for Rust | Not supported |
| [`blasto:azure`](azure.md) | Saves files, sends messages and reads secrets on Azure. | The official Azure SDK for Rust | Not supported |
| [`blasto:digitalocean`](digitalocean.md) | Saves files in Spaces and calls the DigitalOcean API. | `aws-sdk-s3` for Spaces and `reqwest` for the API | Not supported |
| [`blasto:cloudflare`](cloudflare.md) | Saves files in R2 and text in Workers KV, and calls the Cloudflare API. | `aws-sdk-s3` for R2 and `reqwest` for the rest | R2 and KV bindings, and Cloudflare's `fetch` |
| [`blasto:crypto`](crypto.md) | Locks private text, protects passwords, signs messages and makes random values. | `aes-gcm`, `argon2`, `hmac` and `sha2` | Cloudflare's Web Crypto, without password hashing |

The native column names the main Rust package each module uses. The two database modules also use `tokio` and `serde_json`. The five cloud modules also use `tokio`. `blasto:redis`, `blasto:gcp` and `blasto:azure` also use `rustls` for secure connections. Spaces and R2 accept the same requests as Amazon S3, so those modules use the S3 package from AWS. `blasto:crypto` also uses `rand`, `uuid`, `base64` and `hex`. An unknown name stops the check and lists the choices.

```text
unknown standard library module `blasto:web`. Choose from `blasto:http`, `blasto:sql`, `blasto:mongodb`, `blasto:redis`, `blasto:memcached`, `blasto:aws`, `blasto:gcp`, `blasto:azure`, `blasto:digitalocean`, `blasto:cloudflare`, `blasto:crypto`
```

## Handle a failure

A call to a module can fail. The service may be down, or the address or key may be wrong. Every module gives you the same three choices.

- **Stop.** Use the call by itself. If it fails, the program stops and prints the reason and the line.
- **Use a backup.** Write `get(url) ?? "closed"` to use other text when the call fails.
- **Decide.** Write `if (const page = get(url)) { ... } else (const reason) { ... }`. The first block gets the reply. The second gets the reason as text.

## Keep secrets out of the code

Never write a password or key in a `.blasto` file. Save it in an environment variable. That is a named value your computer or host keeps for the program. Give Blasto only the name.

```text
get(url, { bearerEnv: "MENU_TOKEN" })
```

A database or cache address works the same way, since it often holds a password. Each module reads its own variable unless you name another one.

| Module | Variable |
| --- | --- |
| `blasto:sql` | `DATABASE_URL` |
| `blasto:mongodb` | `MONGODB_URI` |
| `blasto:redis` | `REDIS_URL` |
| `blasto:memcached` | `MEMCACHED_URL` |

The cloud modules sign in with fixed variables or with a sign-in that your computer or host already has. No option accepts a key. See [AWS](aws.md#sign-in-without-a-key-in-the-code), [Google Cloud](gcp.md#sign-in-without-a-key-in-the-code), [Azure](azure.md#sign-in-without-a-key-in-the-code), [DigitalOcean](digitalocean.md#keep-keys-out-of-the-code) and [Cloudflare](cloudflare.md#use-it-in-a-native-program).

`blasto:crypto` has no variable of its own. Name one in `keyEnv` each time you use a key.

The program reads the value of `MENU_TOKEN` when it runs. The compiler rejects text that does not look like a variable name. The error does not repeat what you typed. This check cannot spot every secret, so review your code before you share it.

## Where modules work

| Build | `blasto:http`, `blasto:sql`, `blasto:redis`, `blasto:crypto` and `blasto:cloudflare` | `blasto:mongodb`, `blasto:memcached`, `blasto:aws`, `blasto:gcp`, `blasto:azure` and `blasto:digitalocean` |
| --- | --- | --- |
| `run`, `build` and `build --emit=rust` | Yes | Yes |
| `serve` and `build --emit=server` | Yes | Yes |
| `build --emit=worker` | Yes. SQL calls use D1, Redis calls use Workers KV and Cloudflare calls use bindings. Crypto calls use Web Crypto. | No |
| `check` and `doc` | Yes | Yes |
| `test` | Offline | Offline |
| `--emit=browser`, `--emit=cgi`, `--emit=asm` and `--target` | No | No |

Where the table says no, the compiler stops and points to the call. `check` and `doc` never send a request. In `test`, every call fails with `the network is off in tests`. For `blasto:crypto` the reason is `crypto calls are off in tests`.

Tests stay offline so they give the same answer each time. Use a backup or an `else` block to test what your program does when a service is down.

## Before the first build

A native program that calls a module uses [Cargo](https://doc.rust-lang.org/cargo/), Rust's build tool. Cargo downloads the Rust packages that the module needs. The first build needs a network connection and can take a few minutes.

- Build once with `build`, then start the finished program. `run` builds again each time.
- Cargo picks the newest matching versions of these packages. Two builds on different days can use different versions.
- The AWS, Google and Azure packages stay at fixed versions that work with Rust 1.88. The packages they depend on can still change.
- The offline SDK cannot download packages, so it cannot build these native programs. It can still build a Worker.
- A program that calls no module builds as before and downloads nothing.

## Add a module

This part is for people who work on the compiler. Each module is one table in `src/stdlib/`. It lists the functions, their inputs, the options and the code for each kind of build. Copy the shape of `src/stdlib/http.rs`, then add the table to `MODULES` in `src/stdlib/mod.rs`. Imports, error messages, target checks, Cargo files and Workers read that list.
