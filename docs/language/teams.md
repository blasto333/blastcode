# Microsoft Teams

**Source preview.** List teams and send a short message to a channel.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `teams.blasto`.

```text
import { listTeams } from "blasto:teams";

function main(): void {
    console.log(listTeams());
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build teams.blasto -o teams
export TEAMS_ACCESS_TOKEN='your-token'
./teams
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
listTeams({ urlEnv: "TEAMS_API_URL", tokenEnv: "TEAMS_ACCESS_TOKEN" })
```

## Function reference

| Function | Result |
| --- | --- |
| `listTeams` | JSON text or `OK`. |
| `listChannels` | JSON text or `OK`. |
| `listMessages` | JSON text or `OK`. |
| `sendMessage` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"TEAMS_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"TEAMS_API_URL"` | The variable with the base address. Default host: `TEAMS_API_URL`, or `https://graph.microsoft.com` when that variable is empty. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
