# WooCommerce

**Source preview.** List products and read an order from a WooCommerce shop.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `woocommerce.blasto`.

```text
import { listProducts } from "blasto:woocommerce";

function main(): void {
    console.log(listProducts("tea"));
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build woocommerce.blasto -o woocommerce
export WOOCOMMERCE_KEY='your-token'
./woocommerce
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
listProducts("tea", { urlEnv: "WOOCOMMERCE_URL", tokenEnv: "WOOCOMMERCE_KEY" })
```

## Function reference

| Function | Result |
| --- | --- |
| `listProducts` | JSON text or `OK`. |
| `getProduct` | JSON text or `OK`. |
| `createProduct` | JSON text or `OK`. |
| `updateProduct` | JSON text or `OK`. |
| `deleteProduct` | JSON text or `OK`. |
| `listOrders` | JSON text or `OK`. |
| `getOrder` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"WOOCOMMERCE_KEY"` | The variable with the access token or password. |
| `urlEnv` | `"WOOCOMMERCE_URL"` | The variable with the base address. Default host: `WOOCOMMERCE_URL`. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
