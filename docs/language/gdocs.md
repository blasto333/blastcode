# Google Docs

**Source preview.** Create a menu document and read its text back.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `gdocs.blasto`.

```text
import { getDocument } from "blasto:gdocs";

function main(): void {
    console.log(getDocument("abc123"));
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build gdocs.blasto -o gdocs
export GOOGLE_DOCS_ACCESS_TOKEN='your-token'
./gdocs
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
getDocument("abc123", { urlEnv: "GOOGLE_DOCS_API_URL", tokenEnv: "GOOGLE_DOCS_ACCESS_TOKEN" })
```

## Function reference

| Function | Result |
| --- | --- |
| `getDocument` | JSON text or `OK`. |
| `createDocument` | JSON text or `OK`. |
| `updateDocument` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"GOOGLE_DOCS_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"GOOGLE_DOCS_API_URL"` | The variable with the base address. Default host: `GOOGLE_DOCS_API_URL`, or `https://docs.googleapis.com` when that variable is empty. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
