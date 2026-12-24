# SMTP

**Source preview.** Send a message, a reply or a forward through an SMTP server.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs and servers. A Worker cannot open this connection.

## Try a call

Save this program as `mail.blasto`.

```text
import { send } from "blasto:smtp";

function main(): void {
    console.log(send('{"to":"sam@cafe.test","subject":"Hi","body":"Tea"}'));
}
```

You need a password in an environment variable. Blasto never accepts a password in a `.blasto` file.

```sh
target/release/blasto build mail.blasto -o mail
export SMTP_URL='127.0.0.1:1025'
export SMTP_USER='cafe'
export SMTP_PASSWORD='your-password'
./mail
```

No AI is involved.

To send or save a draft, pass JSON with `to`, `subject` and `body`. Add `inReplyTo` for a reply, and `attachments` with `filename`, `mimeType` and `contentBase64` for a file.

SMTP sends mail. Use [`blasto:imap`](imap.md) to read the inbox, save drafts and move messages.

## Point at a test server

Set `urlEnv` to the name of a variable that holds `host:port`. Tests can use `127.0.0.1` with a port.

```text
send('{"to":"sam@cafe.test","subject":"Hi","body":"Tea"}', { urlEnv: "SMTP_URL", tokenEnv: "SMTP_PASSWORD" })
```

## Function reference

| Function | Result |
| --- | --- |
| `send` | JSON text or `OK`. |
| `reply` | JSON text or `OK`. |
| `forward` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"SMTP_PASSWORD"` | The variable with the access token or password. |
| `urlEnv` | `"SMTP_URL"` | The variable with the base address. Default host: `SMTP_URL`. |
| `userEnv` | `"SMTP_USER"` | The variable with the user name. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
