# Square

**Source preview.** List payments and customers from a Square account.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `square.blasto`.

```text
import { listPayments } from "blasto:square";

function main(): void {
    console.log(listPayments("tea"));
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build square.blasto -o square
export SQUARE_ACCESS_TOKEN='your-token'
./square
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
listPayments("tea", { urlEnv: "SQUARE_API_URL", tokenEnv: "SQUARE_ACCESS_TOKEN" })
```

## Function reference

| Function | Result |
| --- | --- |
| `listPayments` | JSON text or `OK`. |
| `getPayment` | JSON text or `OK`. |
| `listCustomers` | JSON text or `OK`. |
| `createCustomer` | JSON text or `OK`. |
| `listCatalog` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"SQUARE_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"SQUARE_API_URL"` | The variable with the base address. Default host: `SQUARE_API_URL`, or `https://connect.squareup.com` when that variable is empty. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
