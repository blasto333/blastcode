# Calendly

**Source preview.** List scheduled events and the people who booked them.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `calendly.blasto`.

```text
import { getUser } from "blasto:calendly";

function main(): void {
    console.log(getUser());
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build calendly.blasto -o calendly
export CALENDLY_ACCESS_TOKEN='your-token'
./calendly
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
getUser({ urlEnv: "CALENDLY_API_URL", tokenEnv: "CALENDLY_ACCESS_TOKEN" })
```

## Function reference

| Function | Result |
| --- | --- |
| `getUser` | JSON text or `OK`. |
| `listEvents` | JSON text or `OK`. |
| `getEvent` | JSON text or `OK`. |
| `listInvitees` | JSON text or `OK`. |
| `cancelEvent` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"CALENDLY_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"CALENDLY_API_URL"` | The variable with the base address. Default host: `CALENDLY_API_URL`, or `https://api.calendly.com` when that variable is empty. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
