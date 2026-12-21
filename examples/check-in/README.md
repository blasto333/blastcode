# Check in a pottery class

Five people fit in the studio. Each person takes one seat. Click **Check in one** twice and the page shows **3 seats left**. Check in three more people. With zero seats left, the page says **Class full** and disables check-in. Click **Undo** to free one seat.

The count stays in this browser tab. Refresh to reset it. There are no names, accounts, saved bookings or calls to an AI model.

**Source preview.** Build the compiler from this branch. The released 0.5.0 compiler does not understand `export function`.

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

The browser and Worker builds both use [room.blasto](room.blasto) unchanged. `@GET` lets the Worker answer requests. `export function` lets [build.mjs](build.mjs) select the same calculation with `--emit=browser --function remaining --public-get`. Only `remaining` is available to the page. Anyone who downloads it can inspect the calculation, so keep secrets out of it.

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

The first command checks the starting count of five, three seats left after two arrivals and zero after five. The second checks every attendance count from zero through five on native, WASI, a local Worker adapter and the browser WebAssembly module. All four reject six guests. The Worker and browser both check the limit in `@GET` before calling `remaining`. Calling `room.remaining(6)` directly throws an error.

These tests check the count. The teacher still decides what a sixth visitor should see. The demo shows **Class full**. An invitation to join a waiting list would need a separate change and its own test.

Once all four agree, the report shows the browser module’s results for the two examples saved in Blasto Spec. The separate Blasto AI exercise uses a more detailed report that includes the guest counts.

```json
{"version":1,"operation":"room.seats.v1","revision":1,"results":[{"id":"start","actual":5},{"id":"two","actual":3}]}
```
