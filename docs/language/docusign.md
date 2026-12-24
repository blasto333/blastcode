# DocuSign

**Source preview.** Create an envelope and check whether it is signed.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `docusign.blasto`.

```text
import { listEnvelopes } from "blasto:docusign";

function main(): void {
    console.log(listEnvelopes("tea"));
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build docusign.blasto -o docusign
export DOCUSIGN_ACCESS_TOKEN='your-token'
./docusign
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
listEnvelopes("tea", { urlEnv: "DOCUSIGN_API_URL", tokenEnv: "DOCUSIGN_ACCESS_TOKEN" })
```

## Function reference

| Function | Result |
| --- | --- |
| `listEnvelopes` | JSON text or `OK`. |
| `getEnvelope` | JSON text or `OK`. |
| `createEnvelope` | JSON text or `OK`. |
| `updateEnvelope` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"DOCUSIGN_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"DOCUSIGN_API_URL"` | The variable with the base address. Default host: `DOCUSIGN_API_URL`, or `https://demo.docusign.net` when that variable is empty. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
