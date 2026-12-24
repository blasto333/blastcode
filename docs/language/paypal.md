# PayPal

**Source preview.** Create an order and read its status.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `paypal.blasto`.

```text
import { createOrder } from "blasto:paypal";

function main(): void {
    console.log(createOrder('{"to":"sam@cafe.test","subject":"Hi","body":"Tea"}'));
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build paypal.blasto -o paypal
export PAYPAL_ACCESS_TOKEN='your-token'
./paypal
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
createOrder('{"to":"sam@cafe.test","subject":"Hi","body":"Tea"}', { urlEnv: "PAYPAL_API_URL", tokenEnv: "PAYPAL_ACCESS_TOKEN" })
```

## Function reference

| Function | Result |
| --- | --- |
| `createOrder` | JSON text or `OK`. |
| `getOrder` | JSON text or `OK`. |
| `captureOrder` | JSON text or `OK`. |
| `listOrders` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"PAYPAL_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"PAYPAL_API_URL"` | The variable with the base address. Default host: `PAYPAL_API_URL`, or `https://api-m.paypal.com` when that variable is empty. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
