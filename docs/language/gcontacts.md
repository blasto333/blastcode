# Google Contacts

**Source preview.** Find a customer and save a new contact.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `gcontacts.blasto`.

```text
import { listContacts } from "blasto:gcontacts";

function main(): void {
    console.log(listContacts("tea"));
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build gcontacts.blasto -o gcontacts
export GOOGLE_CONTACTS_ACCESS_TOKEN='your-token'
./gcontacts
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
listContacts("tea", { urlEnv: "GOOGLE_CONTACTS_API_URL", tokenEnv: "GOOGLE_CONTACTS_ACCESS_TOKEN" })
```

## Function reference

| Function | Result |
| --- | --- |
| `listContacts` | JSON text or `OK`. |
| `getContact` | JSON text or `OK`. |
| `createContact` | JSON text or `OK`. |
| `updateContact` | JSON text or `OK`. |
| `deleteContact` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"GOOGLE_CONTACTS_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"GOOGLE_CONTACTS_API_URL"` | The variable with the base address. Default host: `GOOGLE_CONTACTS_API_URL`, or `https://people.googleapis.com` when that variable is empty. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
