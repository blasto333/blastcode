# MongoDB

**Source preview.** Your café takes orders, and each order looks a little different. MongoDB saves each one as a document, which is a small bundle of named values. This program saves an order and finds it again.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Save an order

You need a MongoDB database. You can [install one on your computer](https://www.mongodb.com/docs/manual/installation/). Save this program as `orders.blasto`.

```text
import { findOne, insertOne } from "blasto:mongodb";

function main(): void {
    const id = insertOne("orders", `{"_id":"order-1","item":"Tea","count":2}`);
    console.log(id);
    console.log(findOne("orders", `{"item":"Tea"}`));
}
```

Build it. Then tell it where the database is and run it.

```sh
target/release/blasto build orders.blasto -o orders
export MONGODB_URI='mongodb://127.0.0.1:27017'
export MONGODB_DATABASE='cafe'
./orders
```

On an empty database, it prints the ID and the order.

```text
order-1
{"_id":"order-1","item":"Tea","count":2}
```

`orders` is a collection, which is a group of documents. MongoDB creates it when you save the first one. Run the program again and it stops, because `order-1` is already taken. Leave out `_id` and MongoDB picks a new ID each time.

The first build downloads Rust packages and can take a few minutes. No AI is involved.

## Keep the address out of the code

A MongoDB address often holds a password. Blasto reads it from the `MONGODB_URI` environment variable. To use another variable, give its name.

```text
find("orders", { uriEnv: "CAFE_MONGODB_URI", database: "cafe" })
```

The compiler rejects an address in that spot and does not repeat it in the error. The name of the database is not a secret. Put it in `MONGODB_DATABASE`, name another variable with `databaseEnv` or write it in the code with `database`.

## Search for a customer's text

A filter says which documents you want. `{"item":"Tea"}` matches orders for tea. Use `JSON.stringify` for any text that comes from someone else, so it stays one value.

```text
function orders(item: string): string {
    return find("orders", `{"item":${JSON.stringify(item)}}`) ?? "[]";
}
```

Do not let a visitor write the whole filter. They could read or change other documents.

An ID that MongoDB picked needs a longer form. Put the ID text inside `$oid`.

```text
findOne("orders", `{"_id":{"$oid":"65f0c0ffee65f0c0ffee65f0"}}`)
```

Replies use the same form for these IDs. Dates look like `{"$date":"2026-01-31T09:00:00Z"}`.

## Change or remove an order

`updateOne` changes the first document that matches. `$set` names the values to change.

```text
const changed = updateOne("orders", `{"_id":"order-1"}`, `{"$set":{"count":3}}`);
const removed = deleteOne("orders", `{"_id":"order-1"}`);
```

Each returns a count as text. It is `1` when a document changed and `0` when nothing did. An empty filter, `{}`, matches any document. Name the one you mean.

## Plan for a failure

A call by itself stops the program when it fails. Add a backup after `??` or read the reason in an `else` block.

```text
if (const order = findOne("orders", `{"item":"Tea"}`)) {
    console.log(order);
} else (const reason) {
    console.log(reason);
}
```

With no match, the reason is `no document matched`. `find` returns `[]` instead, which is not a failure.

`blasto test` never opens a database. Every call fails with `the network is off in tests`, so you can test your backup.

## Where it runs

Use this module in a native program or a native server. It does not run on Cloudflare Workers. It uses `mongodb`, the official Rust package, which opens its own network connections. A Blasto program in a Worker cannot do that. The compiler stops before it builds anything.

```text
`blasto:mongodb` does not support Cloudflare Workers. Use a native program or a native server
```

In a Worker, use [`blasto:sql`](sql.md#use-it-in-a-cloudflare-worker) with Cloudflare D1. You can also put a small web service in front of MongoDB and call it with [`blasto:http`](http.md).

Browser, CGI, assembly and `--target` builds do not support these calls either. See [where modules work](stdlib.md#where-modules-work).

## Function reference

| Function | Result |
| --- | --- |
| `find(collection, filter)` | Every match, as a JSON list. |
| `findOne(collection, filter)` | The first match, as a JSON object. It fails if there is none. |
| `insertOne(collection, document)` | The ID of the new document. |
| `updateOne(collection, filter, update)` | How many documents changed, `0` or `1`. |
| `deleteOne(collection, filter)` | How many documents were removed, `0` or `1`. |

Every input is a string. The filter, document and update hold a JSON object. You can leave the filter out of `find` and `findOne` to match everything. Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `uriEnv` | `"MONGODB_URI"` | The variable with the address. |
| `databaseEnv` | `"MONGODB_DATABASE"` | The variable with the name of the database. |
| `database` | None | The name itself, in quotes. Use it instead of `databaseEnv`. |

## Limits

- A filter and document together can hold up to 1 MiB. So can a reply. Use a narrower filter if a search finds too much.
- An update needs operators such as `$set` or `$inc`. This module does not replace whole documents.
- A call stops after 30 seconds in a program and after 4 seconds in a native server.
- Check before you save an order again after a failure. The first try may have worked.

| Reason | What to check |
| --- | --- |
| `missing environment variable NAME` | The variable is set where the program runs. |
| `environment variable NAME is not a valid MongoDB address` | The address starts with `mongodb://` or `mongodb+srv://`. Encode special characters in the password. |
| `could not connect to the database` | The database is running and accepts connections from this computer. |
| `the database refused the user name or password` | The user name and password in the address. |
| `a document with the same unique value already exists` | The `_id` or another value that must be unique. |
| `a filter or document is not valid JSON` | Quotes and commas. Use `JSON.stringify` for text. |
| `the database rejected the request with code ...` | Look up the code in the [MongoDB list](https://www.mongodb.com/docs/manual/reference/error-codes/). |

Reasons never include the address, a filter or a document.
