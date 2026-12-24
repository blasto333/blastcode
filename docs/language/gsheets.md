# Google Sheets

**Source preview.** Read and write the prices on a café spreadsheet.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `gsheets.blasto`.

```text
import { getSpreadsheet } from "blasto:gsheets";

function main(): void {
    console.log(getSpreadsheet("abc123"));
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build gsheets.blasto -o gsheets
export GOOGLE_SHEETS_ACCESS_TOKEN='your-token'
./gsheets
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
getSpreadsheet("abc123", { urlEnv: "GOOGLE_SHEETS_API_URL", tokenEnv: "GOOGLE_SHEETS_ACCESS_TOKEN" })
```

## Function reference

| Function | Result |
| --- | --- |
| `getSpreadsheet` | JSON text or `OK`. |
| `getValues` | JSON text or `OK`. |
| `updateValues` | JSON text or `OK`. |
| `createSpreadsheet` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"GOOGLE_SHEETS_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"GOOGLE_SHEETS_API_URL"` | The variable with the base address. Default host: `GOOGLE_SHEETS_API_URL`, or `https://sheets.googleapis.com` when that variable is empty. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
