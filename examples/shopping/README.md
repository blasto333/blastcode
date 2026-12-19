# A shopping list that remembers the milk

Add tea, check off the milk, close the page and open it again. You can remove an item and undo the removal. Your groceries stay in this browser.

## Build the example

Use the latest Blasto source after 0.4.0 with Rust, a native linker and Python 3. From the root of the checkout on macOS or Linux, run these commands.

```sh
rustup target add wasm32-wasip1
cargo build --release --locked
export PATH="$PWD/target/release:$PATH"
cd examples/shopping
blasto test list.blasto
python3 build.py --output ../../target/shopping
```

Expect two tests to pass. Open `target/shopping/Blasto-Shopping-List.html` from the checkout. The file contains the compiled program, page and styles. The builder saves the same bytes as `index.html` for a local server. It can work offline. Use a new output directory for each build.

Local file storage varies by browser. For a consistent address, you can serve the same build on your computer instead. From the checkout root run `python3 -m http.server 8764 --bind 127.0.0.1 --directory target/shopping`. Open `http://127.0.0.1:8764/` and press Ctrl+C in the terminal when finished.

## Find the code that cleans up a name

If your assistant can only read files, start with [blasto-map.json](blasto-map.json). Search for `grocery`, then open `list.blasto` at the listed line. After source edits run `blasto map --save` from this folder and verify it with `blasto map --check`.

From this folder in a source build after 0.4.0, run `blasto map --find grocery --notes`. The [local map](../../docs/language/documentation.md#find-a-function-in-a-project) finds `grocery` in `list.blasto` and shows its rule from `blasto.context.json`. Use `--source` to see the function. The browser runs the compiled code and never needs the notes.

## Where the code runs

- [page.blasto](page.blasto) prints the initial page with a Blasto template. At build time, [build.py](build.py) places the styles, WebAssembly and scripts between the two parts of the page. Both files use the same code.
- [list.blasto](list.blasto) creates an `Item` record with a name and a check mark. The `grocery` helper trims the name and returns the whole record. The `item` helper turns it into JSON for JavaScript. This runs in WebAssembly on your device.
- [app.mjs](app.mjs) calls `shop.item(name, bought)`. JavaScript updates the screen, handles undo and saves up to 100 items in browser storage. Reloading an empty list keeps it empty.

Use the same browser profile and address to reopen the list. The standalone file and local server have separate storage. Clearing browser data can remove your list. The footer warns if changes only last until you close the page. This example uses no accounts, AI service or database.
