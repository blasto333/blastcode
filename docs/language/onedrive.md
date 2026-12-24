# OneDrive

**Source preview.** Save a menu file in OneDrive and read it back.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `onedrive.blasto`.

```text
import { listFiles } from "blasto:onedrive";

function main(): void {
    console.log(listFiles("tea"));
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build onedrive.blasto -o onedrive
export ONEDRIVE_ACCESS_TOKEN='your-token'
./onedrive
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
listFiles("tea", { urlEnv: "ONEDRIVE_API_URL", tokenEnv: "ONEDRIVE_ACCESS_TOKEN" })
```

## Function reference

| Function | Result |
| --- | --- |
| `listFiles` | JSON text or `OK`. |
| `download` | JSON text or `OK`. |
| `upload` | JSON text or `OK`. |
| `deleteFile` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"ONEDRIVE_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"ONEDRIVE_API_URL"` | The variable with the base address. Default host: `ONEDRIVE_API_URL`, or `https://graph.microsoft.com` when that variable is empty. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
