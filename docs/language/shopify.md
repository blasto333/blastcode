# Shopify

**Source preview.** List products and read an order from a Shopify shop.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `shopify.blasto`.

```text
import { listProducts } from "blasto:shopify";

function main(): void {
    console.log(listProducts("tea"));
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build shopify.blasto -o shopify
export SHOPIFY_ACCESS_TOKEN='your-token'
./shopify
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
listProducts("tea", { urlEnv: "SHOPIFY_STORE_URL", tokenEnv: "SHOPIFY_ACCESS_TOKEN" })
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
| `tokenEnv` | `"SHOPIFY_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"SHOPIFY_STORE_URL"` | The variable with the base address. Default host: `SHOPIFY_STORE_URL`. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
