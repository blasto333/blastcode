# Offline SDK for Linux x64

Want to build and run Blasto without an internet connection? The optional offline SDK includes the tools and examples for a Linux x64 computer with glibc. Blasto 0.6.0 is the current compiler release. The last verified SDK artifact on `main` was built from the 0.5.0 source, so that kit reports 0.5.0. A kit built from this checkout uses the version in `Cargo.toml`.

## Get the artifact

Use a kit built from the Blasto 0.5.0 source if you download the last verified artifact. The 0.4.0 release uses earlier syntax. While online, open the [verified 0.5.0 build](https://github.com/blastoinc/blasto/actions/runs/50584124975). GitHub requires sign-in and keeps artifacts for a limited time. If the artifact is available, download and unzip `blasto-sdk-linux-x64`. Otherwise, [build the kit from source](https://github.com/blastoinc/blasto/tree/main/packaging/sdk#build-the-kit-from-source). The commands below use the 0.5.0 archive names from that verified build.

In the folder with `SHA256SUMS`, verify the archive before extracting it.

```sh
sha256sum -c SHA256SUMS
tar -xJf blasto-sdk-0.5.0-linux-x64.tar.xz
cd blasto-sdk-0.5.0-linux-x64
./bin/blasto doctor
```

Check for `Offline SDK: x86_64-unknown-linux-musl + wasm32-wasip1` and a successful native link. Keep the folder together. Run `./bin/blasto` to select its compiler.

## Verify a program

Say hello, then count the seats for three guests and one staff member.

```sh
./bin/blasto run examples/hello.blasto
./bin/blasto run examples/tickets.blasto
```

```output
Hello, Blasto!
4
```

## Check a rule offline

If `./bin/blasto --help` lists `test.each`, run `./bin/blasto test examples/empty-cart.blasto`. One example plus [a range of 16 prices](syntax.md#test-a-rule-across-several-prices) gives 17 passes. The native tests need no model, Node.js or internet connection.

## Edit a list offline

[Try to remove a missing item](syntax.md#keep-the-list-after-a-failed-edit). Then build a small program that adds bread to a list you give it.

```sh
./bin/blasto run examples/remove-item.blasto
./bin/blasto build examples/pantry.blasto -o pantry
printf '%s\n' '["Milk"]' | ./pantry Bread
```

The first example leaves the milk in place. The last command prints `["Milk","Bread"]`. Try [a number instead of a name](cli.md#find-the-bad-item) to see where the list needs a correction. [Save the result to a new file](cli.md#read-a-grocery-list-from-a-file) with `./bin/blasto run` and `--save-as`.

## Choose the output

Build a WebAssembly command and a [local web server](web.md) from the same file.

```sh
./bin/blasto build examples/web.blasto --target wasm32-wasip1 --release -o ./web.wasm
./bin/blasto build examples/web.blasto --emit=server --release -o ./web
./web --port 3000
```

The WebAssembly command runs `main` in a WASI runtime. The native server listens at `http://127.0.0.1:3000/`. Stop it with Ctrl+C.

Build a [Worker](worker.md) into a new folder with `./bin/blasto build examples/migration/cart.blasto --emit=worker --release -o cart-worker`. Creating these files works offline. Running the local web preview requires Wrangler.

## Check a fix in Docker

Want to check an AI suggestion without giving it access to your project folder? Use a current Linux x64 SDK and local Docker with cgroup v2. Download the pinned Node.js image once while online.

```sh
docker pull "$(cat isolate-image.txt)"
```

Now you can disconnect. From the extracted SDK directory, check two guest list tests and the saved shopping cart fix.

```sh
./bin/blasto test examples/gate.blasto --isolate
./bin/blasto fix examples/cart.blasto --reply examples/repair/cart-reply.json --isolate --json
```

Expect `"tests":3`, `"model_called":false` and `"applied":false` for the fix. The cart file keeps its original contents. The check runs compilation and tests inside a temporary container. Docker gets read-only access to the SDK compiler and its toolchain. The CLI sends the selected source, reply and any extra test file over standard input after checking the limits. It never mounts the project directory.

You can also check a saved answer for a missing calculation. The extra case checks four $5 tickets. Expect `"hidden_tests":1` for that example.

```sh
./bin/blasto generate examples/generation/quote.blasto --function quote --reply examples/generation/reply.json --hidden-tests examples/generation/quote.tests --isolate --json
```

## Reproduce the bug before asking for a fix

Run `./bin/blasto --help` and look for `--isolate` on the `replay` line. Download the pinned image as shown above.

First, ask what went wrong with the cart.

```sh
./bin/blasto replay examples/cart.blasto --function total --isolate --json
```

The test expected $15 for three $5 items and got $8. Look for `"got":"8"` and `"want":"15"`. Exit status 0 here means the failure was reproduced. The report includes the faulty formula and a revision that identifies this copy of the source. It has no `ok` field yet. Review the [report](repair.md) for private data before sharing it.

Next, check a saved suggestion in a fresh container.

```sh
./bin/blasto replay examples/cart.blasto --function total --reply examples/repair/cart-reply.json --isolate --json
```

Look for `"ok":true`, `"tests":3` and `"applied":false`. The new formula passed three tests on native and WASI builds. The file stays unchanged. If Blasto reports `stale`, the answer belongs to a different revision. Reproduce the failure again and get a new answer.

Neither command contacts a model. The container supplies Node.js. To ask a local model between those checks, [review the report and use `propose`](repair.md) with Node.js 22+ on the host. For extra tests that stay out of the report, use `fix --reply` with `--hidden-tests` and `--isolate`.

## Isolation limits

The container runs as a non-root user without external networking, with a read-only root and up to 256 MiB of scratch space. It requires a limit of one CPU, 768 MiB of memory and 128 processes or fewer. Verification has an 80-second timeout inside the container. Each test executable still has five seconds. The host limits source files to 256 KiB and replies to 16 KiB.

Use `--isolate` with `test`, `replay`, `fix --reply` or `generate --reply`. Only `fix` and `generate` accept a `--hidden-tests` file up to 16 KiB in this mode. A live model request or a file edit is rejected. Set `DOCKER_HOST` to a local Unix socket if you need a different path. A custom `DOCKER_CONTEXT` is unsupported. If Docker cannot enforce the limits, the CLI stops with `isolation` and never retries on the host. Check the Docker daemon, image and SDK permissions. An isolated diagnostic may name `/tmp/program.blasto`, the copy inside the container. Use a trusted SDK and Docker daemon. Containers still share a kernel with the host.

## Offline checks for agents

Read `AGENTS.md` and the chapters in `docs/language/`. Check the web example before starting the server.

```sh
./bin/blasto check examples/web.blasto --json
./bin/blasto doc examples/web.blasto --json
./bin/blasto test examples/web.blasto --json
```

Require exit status 0 and `ok: true` for each command. Inspect `functions` for each `route` and its paths, inputs and output fields. Check the test results.

The SDK includes Rust 1.88, `rust-lld`, libraries for both targets and precompiled HTTP dependencies. Native builds default to `x86_64-unknown-linux-musl`. These commands need no separate Cargo, C compiler or Node.js installation. Install Node.js 22+ separately for `propose` or when running WASI tests, `fix`, `generate` or `replay` outside Docker.
