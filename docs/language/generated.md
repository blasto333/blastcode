# Generated reference

Need one list of library functions, modules and commands? Build the compiler, then generate the docs bundle from that same compiler.

```sh
cargo build --release --locked
python3 scripts/generate-docs.py --blasto target/release/blasto
```

The command writes `docs/generated/`. Open `docs/generated/html/index.html` for the human pages. Coding agents can start with `docs/generated/llms.txt` or read `docs/generated/llms-full.txt` in one request.

The compiler is the source of truth:

```sh
target/release/blasto doc --builtins --json
target/release/blasto doc --stdlib --json
target/release/blasto doc --cli --json
target/release/blasto doc --errors --json
target/release/blasto doc --reference --json
```

`--stdlib` lists every `blasto:*` module, each function signature, a short description, a code example and whether the module runs on a native program or a Cloudflare Worker. See [target support](stdlib.md#where-modules-work) for CGI forms and portable modules. `--cli` lists every compiler command with flags and runnable examples. `--reference` prints builtins, the standard library, CLI commands and error codes together.

The generator also runs the examples in [examples/docs](../../examples/docs/README.md). A broken example or a stale committed file fails CI.

To check that the committed bundle matches the compiler:

```sh
python3 scripts/generate-docs.py --blasto target/release/blasto --check
```

On `main`, GitHub Actions uploads `docs/generated` as the `blasto-docs` artifact. If `WEBSITE_DISPATCH_TOKEN` is set, the same job asks the website build to refresh [https://blasto.dev/blasto/guide/](https://blasto.dev/blasto/guide/). If the secret is missing, the job skips that step.
