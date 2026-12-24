# TikTok

**Source preview.** List a creator's videos.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `tiktok.blasto`.

```text
import { listVideos } from "blasto:tiktok";

function main(): void {
    console.log(listVideos("tea"));
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build tiktok.blasto -o tiktok
export TIKTOK_ACCESS_TOKEN='your-token'
./tiktok
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
listVideos("tea", { urlEnv: "TIKTOK_API_URL", tokenEnv: "TIKTOK_ACCESS_TOKEN" })
```

## Function reference

| Function | Result |
| --- | --- |
| `listVideos` | JSON text or `OK`. |
| `getVideo` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"TIKTOK_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"TIKTOK_API_URL"` | The variable with the base address. Default host: `TIKTOK_API_URL`, or `https://open.tiktokapis.com` when that variable is empty. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
