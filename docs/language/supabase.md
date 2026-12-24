# Supabase

**Source preview.** Your café keeps the menu in Supabase, a hosted database with a web API. This program reads the menu and can add a row.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Read the menu

You need a Supabase project. Save this program as `menu.blasto`.

```text
import { select } from "blasto:supabase";

function main(): void {
    console.log(select("menu", "select=name,price"));
}
```

Build it. Then give it the project address and key, and run it.

```sh
target/release/blasto build menu.blasto -o menu
export SUPABASE_URL='https://your-project.supabase.co'
export SUPABASE_KEY='your-anon-or-service-key'
./menu
```

It prints the rows as JSON text. The first build downloads Rust packages and can take a few minutes. No AI is involved.

## Keep keys out of the code

Never write a key in a `.blasto` file. Name the environment variable instead.

```text
select("menu", "select=name", { tokenEnv: "CAFE_SUPABASE_KEY" })
```

The default variables are `SUPABASE_URL`, `SUPABASE_KEY` and `SUPABASE_SCHEMA`. The compiler rejects text that does not look like a variable name and does not repeat it.

## Plan for a failure

A call by itself stops the program when it fails. Add a backup after `??` or read the reason in an `else` block.

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

## Where it runs

This module works in native programs, native servers and Cloudflare Workers. A Worker uses the same REST calls. For a local test, `SUPABASE_URL` may be `http://127.0.0.1`.

## Function reference

| Function | Result |
| --- | --- |
| `select(table, query)` | Matching rows as JSON text. |
| `insert(table, row)` | The saved row, or `OK`. |
| `update(table, query, row)` | The changed rows, or `OK`. |
| `remove(table, query)` | `OK` when the rows are gone. |

Every function returns a `string` and accepts `endpointEnv`, `tokenEnv` and `extraEnv`.
