# Asana

**Source preview.** List tasks and mark one done.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `asana.blasto`.

```text
import { listTasks } from "blasto:asana";

function main(): void {
    console.log(listTasks("tea"));
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build asana.blasto -o asana
export ASANA_ACCESS_TOKEN='your-token'
./asana
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
listTasks("tea", { urlEnv: "ASANA_API_URL", tokenEnv: "ASANA_ACCESS_TOKEN" })
```

## Function reference

| Function | Result |
| --- | --- |
| `listTasks` | JSON text or `OK`. |
| `getTask` | JSON text or `OK`. |
| `createTask` | JSON text or `OK`. |
| `updateTask` | JSON text or `OK`. |
| `deleteTask` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"ASANA_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"ASANA_API_URL"` | The variable with the base address. Default host: `ASANA_API_URL`, or `https://app.asana.com` when that variable is empty. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
