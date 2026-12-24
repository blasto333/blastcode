# Fastmail

**Source preview.** Read the café inbox, save a draft and send a reply from Fastmail.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `mail.blasto`.

```text
import { listMessages } from "blasto:fastmail";

function main(): void {
    console.log(listMessages("tea"));
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build mail.blasto -o mail
export FASTMAIL_ACCESS_TOKEN='your-token'
./mail
```

No AI is involved.

To send or save a draft, pass JSON with `to`, `subject` and `body`. Add `inReplyTo` for a reply, and `attachments` with `filename`, `mimeType` and `contentBase64` for a file.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
listMessages("tea", { urlEnv: "FASTMAIL_API_URL", tokenEnv: "FASTMAIL_ACCESS_TOKEN" })
```

## Function reference

| Function | Result |
| --- | --- |
| `listMessages` | JSON text or `OK`. |
| `listThreads` | JSON text or `OK`. |
| `getMessage` | JSON text or `OK`. |
| `getAttachment` | JSON text or `OK`. |
| `listDrafts` | JSON text or `OK`. |
| `createDraft` | JSON text or `OK`. |
| `updateDraft` | JSON text or `OK`. |
| `deleteDraft` | JSON text or `OK`. |
| `send` | JSON text or `OK`. |
| `sendDraft` | JSON text or `OK`. |
| `listLabels` | JSON text or `OK`. |
| `createLabel` | JSON text or `OK`. |
| `deleteLabel` | JSON text or `OK`. |
| `addLabel` | JSON text or `OK`. |
| `removeLabel` | JSON text or `OK`. |
| `markRead` | JSON text or `OK`. |
| `markUnread` | JSON text or `OK`. |
| `archive` | JSON text or `OK`. |
| `trash` | JSON text or `OK`. |
| `deleteMessage` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"FASTMAIL_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"FASTMAIL_API_URL"` | The variable with the base address. Default host: `FASTMAIL_API_URL`, or `https://api.fastmail.com` when that variable is empty. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
