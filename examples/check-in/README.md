# Check in a pottery class

Five people fit in the studio. Click **Check in one** twice and the page shows **3 seats left**. The fifth arrival fills the class. Try **Undo** to free a seat.

The count stays in this browser tab. Refresh to reset it. There are no names, accounts, saved bookings or calls to an AI model.

## Make a single file you can open offline

Build the CLI with Rust 1.88, the WASI target and Node 24 as described below. Run `node examples/check-in/offline.mjs target/class.html` from the repository root. Open the new HTML file in a browser. It includes the compiled program, styles and button logic. Use a fresh filename each time. The website can keep its own security policy because this file runs separately.

## Run the app locally

Use the repository root, Rust 1.88 with rustup, Node 24 and Python 3. Pick a fresh output directory for each build.

```sh
rustup target add wasm32-wasip1
cargo build --release --locked
node examples/check-in/browser.mjs target/pottery
python3 -m http.server 8040 --bind 127.0.0.1 --directory target/pottery
```

Open [the local class](http://127.0.0.1:8040/). Stop the server with Ctrl+C. Python only serves the five built files. You can use any local static server that serves JavaScript modules.

[page.blasto](page.blasto) writes the page body with a template. [room.blasto](room.blasto) calculates how many seats are left. After the page loads, [check-in.mjs](check-in.mjs) handles the buttons and calls `room.remaining(guests)` in precompiled WebAssembly.

Both builds use the same page body and button code. [browser.mjs](browser.mjs) loads the styles, scripts and WebAssembly from separate files. [offline.mjs](offline.mjs) puts them all in one HTML file.

In this source preview, [build.mjs](build.mjs) passes the same `room.blasto` file to the compiler with `--emit=browser --function remaining --public-get`. The browser checks the five-guest limit from `@GET` before calling `remaining`. The Worker uses the same limit. Keep the entire calculation public and self-contained. Anyone who downloads the page can inspect its WebAssembly.

## Try the calculation from a terminal

```sh
target/release/blasto run examples/check-in/room.blasto -- 2
```

Expect `3`. The equivalent Worker request `GET /seats?guests=2` returns `{"left":3}`. The page works without a running Worker.

## Check the results

```sh
target/release/blasto test examples/check-in/room.blasto
node examples/check-in/check.mjs
```

The first command runs three examples. The second checks every attendance count from zero through five on native, WASI, a local Worker adapter and the browser WebAssembly module. It also checks that six guests are rejected. The Worker rejects missing and duplicate inputs before calling the helper.

The report shares two examples with the Spec and AI workstreams. It contains the results measured by the browser module after all four targets agreed.

```json
{"version":1,"operation":"room.seats.v1","revision":1,"results":[{"id":"start","actual":5},{"id":"two","actual":3}]}
```
