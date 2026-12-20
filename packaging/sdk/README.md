# Blasto offline SDK for Linux x64

For TypeScript-style Blasto, build the kit from this checkout and keep the bundled examples with it. Older 0.4.0 artifacts use earlier syntax. Check the commit before downloading.

This optional SDK runs on x86-64 GNU/Linux with glibc. The manual GitHub Actions workflow packages the SDK as a build artifact. The standard package registries distribute the thin CLI, which uses the host's Rust compiler.

For the Windows x64 CLI, [download the signed 0.4.0 MSI](https://github.com/blasto333/blasto/releases/download/v0.4.0/Blasto-0.4.0-x64.msi) while [WinGet review is pending](https://github.com/microsoft/winget-pkgs/pull/511276). After the catalog lists Blasto, you can use `winget install --id Blasto333.Blasto --exact --source winget`. See the [Windows guide](../windows/README.md) for build tools.

The SDK bundles Blasto, a pinned Rust 1.88 compiler for the GNU/Linux x64 host, the Linux x64 musl and `wasm32-wasip1` target libraries, a linker and precompiled HTTP dependencies. Once extracted, it can build native programs, standalone HTTP servers and WASI modules offline without a prior installation of Rust, Cargo, Node.js or a C compiler. Keep the directory together. The archive includes an `AGENTS.md` guide and the language reference under `docs/language/` so coding agents can work offline. The toolchain is for Blasto builds and does not install a general Rust development environment.

## Download and verify

Open [Build offline SDK](https://github.com/blasto333/blasto/actions/workflows/sdk.yml) in GitHub Actions. Choose a successful run on `main` for the commit you want. Maintainers can start a build manually with **Run workflow** on `main`. This workflow does not publish a registry release.

Download the `blasto-sdk-linux-x64` artifact. Unzip the GitHub Actions download first. In the directory containing the archive and `SHA256SUMS`, check the checksum before extracting. These example filenames assume a build from a 0.4.0 checkout. Use the version in your archive.

```sh
sha256sum -c SHA256SUMS
tar -xJf blasto-sdk-0.4.0-linux-x64.tar.xz
cd blasto-sdk-0.4.0-linux-x64
./bin/blasto --version
./bin/blasto doctor
```

## Build the kit from source

Maintainers building the kit locally need Python 3.11+, Rust 1.88.0 on x64 GNU/Linux, the `x86_64-unknown-linux-musl` and `wasm32-wasip1` targets, and `musl-gcc` (Ubuntu package `musl-tools`). Run `python3 packaging/sdk/build.py` from the repository root without credentials. The script fetches the locked compiler and HTTP dependencies before building both offline. The extracted kit needs no Cargo cache.

## Try a build offline

Try a group of three guests with four seats left. The program prints `Alex`. Change the group size to five and it prints `Waitlist`. Then check the web example and build the local server.

```sh
./bin/blasto run examples/gate.blasto -- Alex 4 3
./bin/blasto check examples/web.blasto --json
./bin/blasto doc examples/web.blasto --json
./bin/blasto test examples/web.blasto --json
./bin/blasto build examples/web.blasto --target wasm32-wasip1 --release -o ./web.wasm
./bin/blasto build examples/web.blasto --emit=server --release -o ./web
./web --port 3000
```

Wait for `Listening on http://127.0.0.1:3000`. In a second terminal, ask the server for a greeting.

```sh
curl -sS 'http://127.0.0.1:3000/'
```

Expect `{"message":"Hello, Blasto!"}`. Stop the local server with Ctrl+C.

Build the [cart Worker](../../docs/language/worker.md) offline with `./bin/blasto build examples/migration/cart.blasto --emit=worker --release -o cart-worker`. Check `cart-worker/routes.json` for the `/cart` route. Use a separate installation of Wrangler to run it locally.

## Try a shopping list

In the latest development kit after 0.4.0, try removing a second item when you only have milk. The program tells you the second item is missing and shows the original list. Then build the pantry program and give it a list through a pipe.

```sh
./bin/blasto run examples/remove-item.blasto
./bin/blasto build examples/pantry.blasto -o pantry
printf '%s\n' '["Milk"]' | ./pantry Bread
```

The pantry prints `["Milk","Bread"]`. Both examples work offline. Try [a number instead of a name](../../docs/language/cli.md#find-the-bad-item) to see where the list needs a correction.

## Check a saved fix without sharing a project folder

Use local Docker on Linux x64 with cgroup v2. Download the pinned Node image once from the extracted SDK folder. The next command needs no network connection.

```sh
docker pull "$(cat isolate-image.txt)"
./bin/blasto fix examples/cart.blasto --reply examples/repair/cart-reply.json --isolate --json
```

The container receives one source file, the saved suggestion and any `--hidden-tests` file after verifying the resource limits. The same option works with `generate --reply`. It mounts only the SDK binary and toolchain as read-only. Expect three passing tests on both targets and `applied: false`. See [isolation limits](../../docs/language/sdk.md#isolation-limits) for requirements. Missing controls stop the command.

Recent kits also let you inspect the failure first. If `./bin/blasto --help` lists `--isolate` on the `replay` line, try these commands with the same pinned image.

```sh
./bin/blasto replay examples/cart.blasto --function total --isolate --json
./bin/blasto replay examples/cart.blasto --function total --reply examples/repair/cart-reply.json --isolate --json
```

The first report shows $8 instead of $15. Check it for private data before sharing it. The next run checks the answer in a fresh container. Expect three tests and `"applied":false`. Both runs use the container's Node.js. See the [walkthrough](../../docs/language/sdk.md#reproduce-the-bug-before-asking-for-a-fix).

For a local model suggestion between the two checks, see [Ask for a suggestion](../../docs/language/repair.md#ask-for-a-suggestion-between-two-checks). Only `propose` needs the host model and Node.js 22+ in this workflow. It cannot approve or save the edit.

## Other ways to check code

The SDK omits Node.js. Install Node.js 22+ separately on PATH for WASI tests, `fix`, `generate` or `replay`. For example, run `./bin/blasto test examples/web.blasto --target wasm32-wasip1` to execute the same five tests through Node's WASI host. Emitting a WASI module and running the native server require no JavaScript runtime.
