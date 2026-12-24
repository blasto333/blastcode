# PostgreSQL

**Source preview.** Your café keeps the menu in PostgreSQL. This program reads the rows. On a native computer it talks to the database directly. In a Worker it uses a small REST gateway.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Read the menu

Save this program as `menu.blasto`.

```text
import { query } from "blasto:postgres";

function main(): void {
    console.log(query("SELECT name FROM menu"));
}
```

```sh
target/release/blasto build menu.blasto -o menu
export POSTGRES_URL='postgres://127.0.0.1:5432/cafe'
./menu
```

It prints the rows as JSON text. You can also use [`blasto:sql`](sql.md) for PostgreSQL, MySQL and SQLite in one module.

## Keep the address out of the code

The default variable is `POSTGRES_URL`. For tests, set `POSTGRES_REST_URL` to a local gateway. The compiler rejects an address in the source.

## Where it runs

Native programs use `sqlx`. Workers call the REST gateway named by `POSTGRES_REST_URL`. `blasto test` stays offline.

## Function reference

| Function | Result |
| --- | --- |
| `query(sql, params)` | Every row as a JSON list. |
| `queryOne(sql, params)` | The first row. It fails if there is none. |
| `execute(sql, params)` | How many rows changed. |
