# Google Calendar

**Source preview.** List today's bookings and add a new one.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `gcalendar.blasto`.

```text
import { listEvents } from "blasto:gcalendar";

function main(): void {
    console.log(listEvents("tea"));
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build gcalendar.blasto -o gcalendar
export GOOGLE_CALENDAR_ACCESS_TOKEN='your-token'
./gcalendar
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
listEvents("tea", { urlEnv: "GOOGLE_CALENDAR_API_URL", tokenEnv: "GOOGLE_CALENDAR_ACCESS_TOKEN" })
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
| `tokenEnv` | `"GOOGLE_CALENDAR_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"GOOGLE_CALENDAR_API_URL"` | The variable with the base address. Default host: `GOOGLE_CALENDAR_API_URL`, or `https://www.googleapis.com` when that variable is empty. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
