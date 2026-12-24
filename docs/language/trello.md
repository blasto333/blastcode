# Trello

**Source preview.** List boards and add a card.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `trello.blasto`.

```text
import { listBoards } from "blasto:trello";

function main(): void {
    console.log(listBoards());
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build trello.blasto -o trello
export TRELLO_ACCESS_TOKEN='your-token'
./trello
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
listBoards({ urlEnv: "TRELLO_API_URL", tokenEnv: "TRELLO_ACCESS_TOKEN" })
```

## Function reference

| Function | Result |
| --- | --- |
| `listBoards` | JSON text or `OK`. |
| `listCards` | JSON text or `OK`. |
| `getCard` | JSON text or `OK`. |
| `createCard` | JSON text or `OK`. |
| `updateCard` | JSON text or `OK`. |
| `deleteCard` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"TRELLO_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"TRELLO_API_URL"` | The variable with the base address. Default host: `TRELLO_API_URL`, or `https://api.trello.com` when that variable is empty. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
