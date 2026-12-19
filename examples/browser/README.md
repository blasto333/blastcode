# A ticket desk in Blasto

Select five tickets and the page shows **Two rows** right away. Click **Ask for a price** and the server replies **$20**. Change the count to three and you get **One row**. Ask again for the new price of **$15**.

The browser and the server each run a different Blasto program. This example runs on your own computer. It takes no payments and places no orders.

## Start the ticket desk

**Development checkout after 0.4.0.** Follow the [source setup](../../README.md#install-from-source). You also need rustup, Node.js 22.19+ and npm. Check that the development compiler lists `--emit=browser` in its help. The first run may download tools.

Run these commands from the root of the Blasto repository.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
target/release/blasto test examples/browser/client/rows.blasto
target/release/blasto test examples/browser/server/quote.blasto
target/release/blasto build examples/browser/client/rows.blasto --emit=browser --function seating --release -o examples/browser/public/seat-kit
target/release/blasto build examples/browser/server/quote.blasto --emit=worker --release -o examples/browser/build
npx --yes wrangler@4.176.0 dev --local --config examples/browser/wrangler.jsonc
```

Visit [http://127.0.0.1:8854/](http://127.0.0.1:8854/). Press Ctrl+C to stop the server. No Cloudflare account is needed. To rebuild, move the generated `public/seat-kit` and `build` folders out of the example first. Each build needs a new output directory.

## What runs where?

| Part | Where it runs | What it does |
| --- | --- | --- |
| [client/rows.blasto](client/rows.blasto) | Browser | Checks how many rows the group needs. Each row holds four people. |
| [public/cart.js](public/cart.js) | Browser | Reads the ticket count, calls Blasto and updates the page. |
| [server/quote.blasto](server/quote.blasto) | Local Cloudflare Worker | Sets the price. Tickets cost $5 each, or $4 each for groups of four or more. |

### Check the seats on your device

The browser build writes two files in `public/seat-kit`. JavaScript imports the generated module and loads its WebAssembly program once. Try this in a module next to [cart.js](public/cart.js).

```js
import { Blasto } from "./seat-kit/blasto.mjs";

const shop = await Blasto.load("/seat-kit/program.wasm");
document.getElementById("rows").textContent = shop.seating(5);
```

The last line puts **Two rows** on the page. After loading, each call runs immediately without a network request. Use a fixed path to your own trusted build. Only use short calculations here because they run on the same thread as the page.

### Ask the server for a price

When you click the button, JavaScript sends `GET /quote?quantity=5`. The Worker checks the quantity, runs the price function and sends back `{"dollars":20}`. An extra price parameter is rejected.

Open the **Network** tab in your browser’s developer tools. Reload the page and find `seat-kit/program.wasm`. Change the quantity a few times. The rows update without another download. Click **Ask for a price** and look for `/quote`.

### Keep the two builds separate

[wrangler.jsonc](wrangler.jsonc) serves only [public/](public/) as files. Everything there is visible to visitors, including the compiled seating program. The server build stays in `build/`, outside the public folder. A visitor can change what their browser displays. A real checkout must check permissions, look up prices and confirm the total again on the server. Keep credentials out of both source files.
