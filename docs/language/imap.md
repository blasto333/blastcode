# IMAP

**Source preview.** Read a mailbox on an IMAP server, save a draft and move messages.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs and servers. A Worker cannot open this connection.

## Try a call

Save this program as `mail.blasto`.

```text
import { listMessages } from "blasto:imap";

function main(): void {
    console.log(listMessages("tea"));
}
```

You need a password in an environment variable. Blasto never accepts a password in a `.blasto` file.

```sh
target/release/blasto build mail.blasto -o mail
export IMAP_URL='127.0.0.1:1143'
export IMAP_USER='cafe'
export IMAP_PASSWORD='your-password'
./mail
```

No AI is involved.

To send or save a draft, pass JSON with `to`, `subject` and `body`. Add `inReplyTo` for a reply, and `attachments` with `filename`, `mimeType` and `contentBase64` for a file.

IMAP keeps a copy in Sent. Use [`blasto:smtp`](smtp.md) to deliver the message.

## Point at a test server

Set `urlEnv` to the name of a variable that holds `host:port`. Tests can use `127.0.0.1` with a port.

```text
listMessages("tea", { urlEnv: "IMAP_URL", tokenEnv: "IMAP_PASSWORD" })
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
| `tokenEnv` | `"IMAP_PASSWORD"` | The variable with the access token or password. |
| `urlEnv` | `"IMAP_URL"` | The variable with the base address. Default host: `IMAP_URL`. |
| `userEnv` | `"IMAP_USER"` | The variable with the user name. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
