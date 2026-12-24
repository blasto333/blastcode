# Blasto Playground

With Node.js 20+ and Blasto on your PATH, run this from the checkout.

```sh
node playground/server.mjs
```

Open [the playground](http://127.0.0.1:4173/) and click **Run**. Expect `Hello, Blasto!`. Change the greeting, **Check** it and **Test** the example. Switch presets to try another program. Edits last until you reload. Run calls the local entry point even for the API and Worker examples.

For all five examples, use the current source build and a native Rust toolchain. Run `cargo build --release --locked` first if needed. The server looks in the Cargo target directory for release and debug builds before trying PATH. Set `BLASTO_BIN` to an absolute path to override it. The first run of a library can download Rust dependencies.

**Only run trusted code.** Programs run with your permissions and environment, including access to files, processes and the network. The server listens on loopback. Keep it private. Each command gets a fresh temporary directory, 10 seconds and 256 KiB of output. The JSON request limit is 32 KiB.

Use `node playground/server.mjs --port 4174` to change ports. Press Ctrl+C to stop.
