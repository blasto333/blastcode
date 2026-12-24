# Microsoft Calendar

**Source preview.** List Outlook calendar events and add a booking.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `mscalendar.blasto`.

```text
import { listEvents } from "blasto:mscalendar";

function main(): void {
    console.log(listEvents("tea"));
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build mscalendar.blasto -o mscalendar
export MSCALENDAR_ACCESS_TOKEN='your-token'
./mscalendar
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
listEvents("tea", { urlEnv: "MSCALENDAR_API_URL", tokenEnv: "MSCALENDAR_ACCESS_TOKEN" })
```

## Function reference

| Function | Result |
| --- | --- |
| `listEvents` | JSON text or `OK`. |
| `getEvent` | JSON text or `OK`. |
| `createEvent` | JSON text or `OK`. |
| `updateEvent` | JSON text or `OK`. |
| `deleteEvent` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"MSCALENDAR_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"MSCALENDAR_API_URL"` | The variable with the base address. Default host: `MSCALENDAR_API_URL`, or `https://graph.microsoft.com` when that variable is empty. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
