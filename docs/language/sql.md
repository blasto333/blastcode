# SQL databases

**Source preview.** Your café wants a menu it can change without editing the program. Save the menu in a database, then ask for the items you need.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Save a menu

Start with SQLite. It keeps a whole database in one file on your computer, so there is no server to set up. Save this program as `menu.blasto`.

```text
import { execute, query } from "blasto:sql";

function main(): void {
    execute("CREATE TABLE IF NOT EXISTS menu (name TEXT, price INTEGER)");
    execute("DELETE FROM menu");
    execute("INSERT INTO menu VALUES (?, ?)", `["Tea", 3]`);
    console.log(query("SELECT name, price FROM menu"));
}
```

Build it. Then tell it where the database is and run it.

```sh
target/release/blasto build menu.blasto -o menu
export DATABASE_URL='sqlite://menu.db?mode=rwc'
./menu
```

It prints the menu as JSON.

```text
[{"name":"Tea","price":3}]
```

`mode=rwc` creates `menu.db` if it is missing. The first build downloads Rust packages and can take a few minutes. It also needs a C compiler for SQLite. No AI is involved.

## Choose a database

The start of the address picks the database. The program stays the same if the SQL works in both.

| Where the program runs | Database | How it connects |
| --- | --- | --- |
| Your computer or server | PostgreSQL | `postgres://...` in `DATABASE_URL` |
| Your computer or server | MySQL | `mysql://...` in `DATABASE_URL` |
| Your computer or server | SQLite | `sqlite://...` in `DATABASE_URL` |
| Cloudflare Workers | Cloudflare D1 | A D1 binding named `DB` |

**A Worker uses D1 only.** Native programs use the Rust package `sqlx` to reach PostgreSQL, MySQL and SQLite. That package cannot run in a Worker. A native program cannot open a D1 binding.

An address often holds a password. Keep it in an environment variable, never in the code. To use another variable, give its name.

```text
query("SELECT name FROM menu", { urlEnv: "CAFE_DATABASE_URL" })
```

The compiler rejects an address in that spot and does not repeat it in the error. If the variable is missing, the call fails with `missing environment variable CAFE_DATABASE_URL`.

## Send values separately

A visitor types the name of a drink. Never join that text to your SQL. Someone could type SQL of their own and change your data.

Put a placeholder in the SQL and send the value beside it. `JSON.stringify` turns a list into the JSON text that the call expects.

```text
function find(name: string): string {
    return query("SELECT price FROM menu WHERE name = ?", JSON.stringify([name]));
}
```

For text and numbers together, build the list with a template. Use `JSON.stringify` for every piece of text.

```text
const values = `[${JSON.stringify(name)}, ${price}]`;
execute("INSERT INTO menu VALUES (?, ?)", values);
```

| Database | Placeholders |
| --- | --- |
| PostgreSQL | `$1`, `$2` |
| MySQL | `?` |
| SQLite and D1 | `?` or `?1`, `?2` |

A value can be text, a number, `true`, `false` or `null`. PostgreSQL does not turn text into a date by itself. Name the type, as in `$1::date`.

## Change two things together

Someone buys a cup of tea. You want to save the sale and take one cup from the stock. If only one of them worked, your numbers would be wrong. `transaction` saves both or neither.

```text
import { transaction } from "blasto:sql";

function main(): void {
    const counts = transaction(`[
        {"sql": "INSERT INTO sales VALUES (?, ?)", "params": ["Tea", 3]},
        {"sql": "UPDATE stock SET cups = cups - 1 WHERE name = ?", "params": ["Tea"]}
    ]`);
    console.log(counts);
}
```

It prints how many rows each statement changed.

```text
[1,1]
```

The statements run in order. If one fails, the database undoes the ones before it, and the reason says which one it was, as in `statement 2: the change breaks a rule of the table`. D1 does not say which one.

Send the whole list in one call. Two calls can use different connections, and a Worker starts your function again after each one, so a transaction could not stay open between them. PostgreSQL, MySQL and SQLite run the list between `BEGIN` and `COMMIT`. D1 runs it as one batch, which has the same effect. That is why `BEGIN`, `COMMIT` and `ROLLBACK` are not allowed in the list.

## Plan for a failure

A call by itself stops the program when it fails. Add a backup after `??` or read the reason in an `else` block.

```text
if (const item = queryOne("SELECT name FROM menu WHERE price < 5")) {
    console.log(item);
} else (const reason) {
    console.log(reason);
}
```

`queryOne` returns the first row, such as `{"name":"Tea"}`. With no match, the reason is `no row matched`. `query` returns `[]` instead, which is not a failure.

`blasto test` never opens a database. Every call fails with `the network is off in tests`, so you can test your backup.

## Use it in a Cloudflare Worker

This route lists the menu.

```text
import { query } from "blasto:sql";

@GET("/menu")
function menu(): string {
    return query("SELECT name, price FROM menu") ?? "[]";
}

function main(): void {
    console.log(menu());
}
```

Build the Worker.

```sh
target/release/blasto build menu.blasto --emit=worker --release -o menu-worker
```

Then add your D1 database to `wrangler.jsonc` in the `menu-worker` folder. Cloudflare explains how to [create a D1 database](https://developers.cloudflare.com/d1/get-started/) and find its ID.

```json
"d1_databases": [
  { "binding": "DB", "database_name": "cafe", "database_id": "your-database-id" }
]
```

If you choose another binding name, give it to the call. The name goes in the code because it is not a secret.

```text
query("SELECT name FROM menu", { binding: "MENU_DB" })
```

You can set `urlEnv` and `binding` in the same call. A native program uses the first and a Worker uses the second.

The Worker runs each statement once and then starts your function again with the reply. One visit can make up to 20 calls. See [how a Worker makes calls](http.md#use-it-in-a-cloudflare-worker).

Your route is public. Return only what every visitor may see. Browsers and search engines can open a GET address at any time, so do not change data there.

## Function reference

| Function | Result |
| --- | --- |
| `query(sql, params)` | Every row, as a JSON list of objects. |
| `queryOne(sql, params)` | The first row, as a JSON object. It fails if there is none. |
| `execute(sql, params)` | How many rows changed, as text such as `1`. |
| `transaction(statements)` | How many rows each statement changed, as a JSON list. All of them take effect or none does. |

`sql` is a string. `params` is a JSON list in a string. Leave it out when the SQL has no placeholders. `statements` is a JSON list in a string. Each item has `sql` and can have `params`. Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `urlEnv` | `"DATABASE_URL"` | The variable with the database address. Native programs only. |
| `binding` | `"DB"` | The name of the D1 binding. Workers only. |

## What each column becomes

| Column | In the JSON |
| --- | --- |
| Empty | `null` |
| Whole numbers | A number. |
| `REAL`, `FLOAT`, `DOUBLE` | A number. PostgreSQL can also return `"NaN"` or `"Infinity"`. |
| `NUMERIC`, `DECIMAL` | Text such as `"12.50"`, so no digit is lost. SQLite and D1 save these as numbers and return numbers. |
| `BOOLEAN` | `true` or `false`. D1 returns `1` or `0`. |
| Text | Text. |
| `BLOB`, `BYTEA`, `BINARY` | Base64 text. |
| `DATE`, `TIME` | Text such as `"2026-12-23"` or `"09:30:00"`. |
| `TIMESTAMP`, `DATETIME` | Text such as `"2026-12-23T09:30:00"`. A `Z` at the end means UTC. You see it for `TIMESTAMPTZ` in PostgreSQL and `TIMESTAMP` in MySQL. |
| `UUID`, `JSON`, `JSONB`, `ENUM` | Text. |

SQLite and D1 have no type for dates. They return the text or number you saved.

## Limits

- Send one SQL statement in each call. Calls can use different connections, so `BEGIN` in one call does not cover the next. Use [`transaction`](#change-two-things-together).
- MySQL saves its work at once when a statement such as `CREATE TABLE` changes a table's shape. Leave those out of a transaction.
- A statement with its values can hold up to 1 MiB. So can a reply. Add `LIMIT` to a query that could match many rows. The program loads every matching row before it checks the size.
- Native programs cannot read some less common types, such as lists and time spans in PostgreSQL or shapes in MySQL. Cast them to text in the query, as in `sizes::text`.
- MySQL reports text with a collation that ends in `_bin` as bytes, so it arrives as base64. The JSON and UUID columns of MariaDB do too. Write `CAST(note AS CHAR)` to get text.
- A Worker cannot send a whole number above 9007199254740991. It reads larger ones from D1 with small errors. Cast them to text.
- Give each column in a result its own name. If two share a name, only one remains.
- A call stops after 30 seconds in a native program and after 4 seconds in a native server. D1 sets its own limits.
- Blasto never tries a failed statement again. One that ran out of time may still have changed data. Check before you repeat it.

| Reason | What to check |
| --- | --- |
| `missing environment variable NAME` | The variable is set where the program runs. |
| `environment variable NAME must start with ...` | The address starts with `postgres://`, `mysql://` or `sqlite://`. |
| `missing D1 binding NAME` | `wrangler.jsonc` lists a D1 database with that binding name. |
| `could not connect to the database` | The database is running and the address is right. |
| `could not open the SQLite file` | The folder exists. Add `?mode=rwc` to create the file. |
| `the database refused the user name or password` | The user name and password in the address. |
| `the database rejected the statement with code ...` | The SQL. Look up the code in the guide for your database. D1 gives no code. |
| `the change breaks a rule of the table` | A repeated, missing or disallowed value. |
| `a column has a type this module cannot read` | Cast the column to text in the query. |
| `write the statements as a JSON array ...` | Each item has `sql` and, if you need it, `params`. Nothing else. |

Reasons never include the address, your SQL or a value. Browser, CGI, assembly and non-desktop `--target` builds do not support these calls. See [where modules work](stdlib.md#where-modules-work).
