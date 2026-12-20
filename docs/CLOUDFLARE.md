# Where does Blasto run?

[Try all three on blasto.dev](https://blasto.dev/cloudflare/). The build creates the page, a Cloudflare server answers the greeting button and your browser runs the cart.

| When Blasto runs | Where it runs | What it does | On blasto.dev today |
| --- | --- | --- | --- |
| **At build time** | GitHub Actions | Creates a static HTML file that Cloudflare can serve to every visitor | Yes, the homepage |
| **On each request** | A Cloudflare Worker | Checks a request and sends back a fresh answer | Yes, [the live greeting](https://blasto.dev/api/greeting) |
| **In the browser** | The visitor’s device | Runs a prebuilt WebAssembly program when someone clicks **Run** | Yes, all three demos |

Open [blasto.dev](https://blasto.dev/). **The page is already built.** In the [examples](https://blasto.dev/#examples), select **cart.blasto**. Set the price to $5 and the quantity to 3. Click **Run** to get $15. Change the quantity to 4 and run it again. **Your browser calculates $20.** The quantity stays on your device.

Cloudflare delivers the files. The browser handles the buttons and video controls. The homepage loads without calling the greeting API. Opening the site or running either demo makes no AI call.

## What happens when I click Run on Cloudflare?

Open the [live example](https://blasto.dev/cloudflare/) and select **Run on Cloudflare**. Try it again a few seconds later. The server clock changes even if the greeting stays the same.

1. Your browser requests `GET /api/greeting`. There is no form to fill out.
2. [The Worker](../website/edge.mjs) reads the current hour in UTC. Only that number goes to the [Blasto function](../website/greeting.blasto) running as WebAssembly.
3. Blasto chooses morning, afternoon or evening. The Worker returns JSON with the greeting, server time and a Cloudflare data center code when available.
4. [JavaScript](../website/public/cloudflare/guide.js) puts the reply into the page without reloading. The browser calls this live page structure the DOM. The WebAssembly program never edits it directly.

## How a .blasto file becomes a page

**`home.blasto` → `index.html` → Cloudflare → your browser**

Suppose you want a heading that says **Tea & Cake**. Blasto 0.5.0 can fill in the name and escape the ampersand.

```blasto
function main(): void {
    const shop = "Tea & Cake";
    console.log(html.template("<h1>{{ shop }}</h1>"));
}
```

```output
<h1>Tea &amp; Cake</h1>
```

That output is HTML. The browser reads `&amp;` and displays **&**. The [real homepage](../website/home.blasto) uses the same idea for package names and other repeated text.

1. **Build.** [GitHub Actions](../.github/workflows/website.yml) builds the Blasto compiler. The [site builder](../website/build-docs.mjs) runs `website/home.blasto`. Blasto translates it to Rust, Rust compiles it, and the resulting program prints the page.
2. **Check.** The builder saves the output as `website/public/index.html`. [Tests](../website/test-docs.mjs) run the same program as WebAssembly and check that it prints identical HTML.
3. **Publish.** With publishing enabled, [the deploy script](../website/deploy.mjs) uses Cloudflare’s Wrangler tool to upload the [public folder](../website/wrangler.jsonc). The workflow then [checks the live files](../website/verify-live.mjs).
4. **Visit.** Cloudflare sends the finished page to the browser. A visit needs no Blasto compiler, Rust installation or running copy of `home.blasto`.

## Can a Worker build the page when I visit?

Yes, in the [local experiment](../experiments/agreements/README.md) on this branch. The [website build](../website/README.md#build-five-pages-from-blasto) covers the homepage, Cloudflare guide, docs reader, contact page and 404 page. The experiment adds [a delivery demo](../experiments/agreements/site/delivery.blasto) at `/delivery/`. Try the $14 quote. It fits the $15 budget but needs approval above $10.

Choose when to run the same page programs.

- **Once at build time.** The native programs print HTML. Cloudflare Workers Static Assets serves the saved files.
- **On each request.** The Worker calls the compiled WebAssembly program and returns its HTML. JavaScript handles HTTP. The browser still loads CSS, scripts and Markdown as separate files.

These are local builds. The live site still serves a prebuilt homepage.

## How does JavaScript call Blasto?

Five guests need **Two rows**. In the [ticket desk example](../examples/browser/), JavaScript loads a prebuilt Blasto program once and calls it like a regular function.

```js
import { Blasto } from "./seat-kit/blasto.mjs";

const shop = await Blasto.load();
document.getElementById("rows").textContent = shop.seating(5);
```

[The ticket page](../examples/browser/page.blasto) uses `html.template` for the two headings and the price address. The build picks `/quote` for a Worker or proxy and `/cgi-bin/tickets.cgi/quote` for CGI. Both pages load the same JavaScript file.

The [browser build](language/cli.md#call-blasto-from-javascript) makes both files. `blasto.mjs` loads `program.wasm` from the same folder. WebAssembly calculates the answer on the visitor’s device. JavaScript puts the words on the page.

Change the ticket count after the page loads and the seats update offline. Click **Ask for a price** and JavaScript sends the count to a separate Worker. Keep the price rules and any secrets on the server. Anyone can inspect the files the browser downloads.

## Can I run the ticket desk on my own host?

Yes. The same [price rule](../examples/browser/server/quote.blasto) works with a [standalone server behind Apache or Nginx](../examples/browser/proxy/) or a [CGI program](../examples/browser/cgi/). Choose CGI if your host supports native programs and can pass the route to them. The server starts a new program for each price request. The seating calculation still runs in the browser.

## Is WebAssembly running in my browser?

**Yes, for the demos.** WebAssembly, often called Wasm, is a format for a compiled program. Where it runs depends on who loads it.

- **A Web Worker runs in your browser.** The [demo builder](../website/build-demos.mjs) compiles the greeting, seats and cart examples ahead of time. Clicking **Run** starts a [browser worker](../website/demo-worker.js) with the selected program. It takes your inputs and returns text. It cannot read your files, access the page or make network requests. Visitors can change the inputs. Only the three reviewed programs can run.
- **A Cloudflare Worker runs on Cloudflare’s servers.** Blasto builds a Wasm program and a small JavaScript file that handles web requests. The handler checks inputs, calls the Blasto function marked `@GET` and sends back JSON.

## Which code does the math?

The [cart](../examples/migration/cart.blasto) calls `main`, then `checkout`, then `total`. Here is a small program using the same function.

```blasto
function total(price: i64, quantity: i64): i64 {
    return price * quantity;
}

function main(): void {
    console.log(total(5, 3));
}
```

```output
15
```

In the browser, [app.js](../website/public/app.js) reads the two fields. These two lines show how it runs the selected program and updates the result. The full code also checks for changes while the program is running.

```js
const output = await runDemo(slug, args);
result.textContent = output;
```

Use JavaScript for buttons and screen updates. JavaScript can also do simple math. Choose browser WebAssembly for shared rules you already test in Blasto or work you want to do offline, like searching a downloaded catalog. Measure performance before switching for speed.

## What belongs on a server?

A demo can trust the price you type. A real checkout should look up the price on a server and check that you are allowed to place the order. Keep private data, credentials and final decisions there. The sample cart only multiplies two numbers.

The [same cart file](../examples/migration/cart.blasto) can run in three places. Each gives the same total for three $5 items.

| Try it | What runs | Result |
| --- | --- | --- |
| [Browser demo](https://blasto.dev/#examples) | Your browser runs the prebuilt Wasm program | `15` |
| [Local Cloudflare Worker](language/worker.md#use-a-shopping-cart-instead) | Wrangler simulates a Worker on your computer | `{"total":15}` |
| [Native HTTP server](language/web.md) | A compiled server handles the cart request | `{"total":15}` |

## See the page build for yourself

Follow the [build setup](../README.md#install-from-source), then run these commands from the root of the Blasto 0.5.0 checkout.

```sh
cargo build --release --locked
target/release/blasto test website/home.blasto
target/release/blasto website/home.blasto
```

The last command prints the HTML in your terminal. To include the styles, demos and documentation, follow the [local website guide](../website/README.md#build-the-demos-and-documentation). These commands leave the live site alone.
