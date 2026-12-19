# A ticket desk in Blasto

Select five tickets and the page shows **Two rows** right away. Click **Ask for a price** and the server replies **$20**. Change the count to three and you get **One row**. Ask again for the new price of **$15**.

Blasto builds the page, checks the seats in your browser and calculates prices on a server. This example runs on your own computer. It takes no payments and places no orders.

Choose a [local Cloudflare Worker](#start-with-a-local-cloudflare-worker) or a [standalone server with Apache or Nginx](#run-with-apache-or-nginx). Both use the same seating and pricing rules. On shared hosting, try the [CGI package](cgi/).

## Build the browser files

**Development checkout after 0.4.0.** Follow the [source setup](../../README.md#install-from-source) with rustup. Check that the development compiler lists `--emit=browser` in its help. The first run may download tools.

For the Worker, Apache or Nginx, run these commands from the repository root in a Bash terminal. The [CGI builder](cgi/) handles the page and browser build for shared hosting.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
target/release/blasto test examples/browser/client/rows.blasto
target/release/blasto test examples/browser/server/quote.blasto
target/release/blasto run examples/browser/page.blasto -- false > examples/browser/public/index.html
target/release/blasto build examples/browser/client/rows.blasto --emit=browser --function seating --release -o examples/browser/public/seat-kit
```

To change the page, edit [page.blasto](page.blasto) and repeat the `run` command. The `section_heading` function formats both sections. Passing `false` selects `/quote` as the price address. Git ignores the generated `public/index.html`.

Choose one of the two server options below. Each build needs a new output directory. Before rebuilding, move the generated `public/seat-kit` and any Worker `build` folder out of the example.

## Start with a local Cloudflare Worker

Use Node.js 22.19+ and npm to run Wrangler. The first run may download it.

```sh
target/release/blasto build examples/browser/server/quote.blasto --emit=worker --release -o examples/browser/build
npx --yes wrangler@4.176.0 dev --local --config examples/browser/wrangler.jsonc
```

Visit [http://127.0.0.1:8854/](http://127.0.0.1:8854/). Press Ctrl+C to stop the server. No Cloudflare account is needed.

## Run with Apache or Nginx

After [building the browser files](#build-the-browser-files), run these commands from the repository root to start the price server.

```sh
target/release/blasto build examples/browser/server/quote.blasto --emit=server --release -o target/ticket-server
./target/ticket-server --port 3000
```

In another terminal, ask for five tickets. You should get `{"dollars":20}`.

```sh
curl -sS 'http://127.0.0.1:3000/quote?quantity=5'
```

Follow the [Apache or Nginx setup](proxy/) to open the full page. Apache or Nginx serves [public/](public/) and forwards `/quote` requests to the Blasto program on the same machine. The compiled program runs without Blasto, Rust or Node.js installed. Press Ctrl+C to stop it.

## What runs where?

| Part | Where it runs | What it does |
| --- | --- | --- |
| [page.blasto](page.blasto) | Build machine | Writes the HTML and chooses the price address. |
| [client/rows.blasto](client/rows.blasto) | Browser | Checks how many rows the group needs. Each row holds four people. |
| [public/cart.js](public/cart.js) | Browser | Reads the ticket count, calls Blasto and updates the page. |
| [server/quote.blasto](server/quote.blasto) | Worker, standalone server or CGI | Sets the price. Tickets cost $5 each, or $4 each for groups of four or more. |

### Check the seats on your device

The browser build writes two files in `public/seat-kit`. JavaScript imports the generated module and loads its WebAssembly program once. Try this in a module next to [cart.js](public/cart.js).

```js
import { Blasto } from "./seat-kit/blasto.mjs";

const shop = await Blasto.load("/seat-kit/program.wasm");
document.getElementById("rows").textContent = shop.seating(5);
```

The last line puts **Two rows** on the page. After loading, each call runs immediately without a network request. Use a fixed path to your own trusted build. Only use short calculations here because they run on the same thread as the page.

### Ask the server for a price

JavaScript reads the price address from the page. When you click the button for five tickets, it sends `GET /quote?quantity=5` to the Worker or standalone server. The CGI page uses `/cgi-bin/tickets.cgi/quote?quantity=5`. The server checks the quantity, runs the price function and sends back `{"dollars":20}`. An extra price parameter is rejected.

Open the **Network** tab in your browser’s developer tools. Reload the page and find `seat-kit/program.wasm`. Change the quantity a few times. The rows update without another download. Click **Ask for a price** and look for `/quote`.

### Keep server files private

Serve only [public/](public/) as files, as shown in [wrangler.jsonc](wrangler.jsonc) and the [proxy examples](proxy/). Everything there is visible to visitors, including the compiled seating program. Keep server builds outside that folder. A visitor can change what their browser displays. A real checkout must check permissions, look up prices and confirm the total again on the server. Keep credentials out of the source files.
