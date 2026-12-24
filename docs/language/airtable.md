# Airtable

**Source preview.** List and update rows in a café base.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `airtable.blasto`.

```text
import { listRecords } from "blasto:airtable";

function main(): void {
    console.log(listRecords("abc123", "today"));
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build airtable.blasto -o airtable
export AIRTABLE_ACCESS_TOKEN='your-token'
./airtable
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
listRecords("abc123", "today", { urlEnv: "AIRTABLE_API_URL", tokenEnv: "AIRTABLE_ACCESS_TOKEN" })
```

## Function reference

| Function | Result |
| --- | --- |
| `listRecords` | JSON text or `OK`. |
| `getRecord` | JSON text or `OK`. |
| `createRecord` | JSON text or `OK`. |
| `updateRecord` | JSON text or `OK`. |
| `deleteRecord` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"AIRTABLE_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"AIRTABLE_API_URL"` | The variable with the base address. Default host: `AIRTABLE_API_URL`, or `https://api.airtable.com` when that variable is empty. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
