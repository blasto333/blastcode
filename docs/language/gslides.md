# Google Slides

**Source preview.** Create a short slide deck for the daily specials.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `gslides.blasto`.

```text
import { getPresentation } from "blasto:gslides";

function main(): void {
    console.log(getPresentation("abc123"));
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build gslides.blasto -o gslides
export GOOGLE_SLIDES_ACCESS_TOKEN='your-token'
./gslides
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
getPresentation("abc123", { urlEnv: "GOOGLE_SLIDES_API_URL", tokenEnv: "GOOGLE_SLIDES_ACCESS_TOKEN" })
```

## Function reference

| Function | Result |
| --- | --- |
| `getPresentation` | JSON text or `OK`. |
| `createPresentation` | JSON text or `OK`. |
| `updatePresentation` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"GOOGLE_SLIDES_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"GOOGLE_SLIDES_API_URL"` | The variable with the base address. Default host: `GOOGLE_SLIDES_API_URL`, or `https://slides.googleapis.com` when that variable is empty. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
