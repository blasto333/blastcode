# Error codes

- `parse` — The file has a syntax or type mistake.
  Example: `blasto check broken.blasto --json`
- `usage` — The command line is incomplete or mixes flags that cannot go together.
  Example: `blasto check --json --openapi`
- `io` — A file could not be read or written.
  Example: `blasto check missing.blasto --json`
- `target` — This build target cannot run the requested module or feature.
  Example: `blasto build app.blasto --target wasm32-wasip1`
- `toolchain` — A required tool such as Cargo, a linker or Node.js is missing.
  Example: `blasto doctor`
- `compile` — The generated Rust program failed to compile.
  Example: `blasto build app.blasto --emit=rust`
- `runtime` — A test or program stopped while running.
  Example: `blasto test app.blasto --json`
- `no_tests` — The file has no test cases for this command.
  Example: `blasto test examples/hello.blasto`
- `import` — A PHP import or file import could not be read.
  Example: `blasto import php missing.php --list --json`
- `browser` — A browser build needs a pure helper and supported types.
  Example: `blasto build app.blasto --emit=browser --function price`
- `route` — A Worker or public route check failed.
  Example: `blasto doctor --target=cloudflare-workers app.blasto --json`
- `function` — The named function is missing.
  Example: `blasto doc app.blasto --affected missing --json`
- `inputs` — Command-line or reading-prompt inputs do not match main.
  Example: `blasto doc --read-prompt app.blasto --json -- 1`
- `scope` — The selected helper cannot be used for this repair or generation step.
  Example: `blasto replay app.blasto --function price --json`
- `expression` — A replacement expression is not allowed.
  Example: `blasto replay app.blasto --function price --reply reply.json --json`
- `stale` — The source changed after the saved reply or report was made.
  Example: `blasto replay app.blasto --function price --reply reply.json --json`
- `reply` — A saved model reply is missing or invalid.
  Example: `blasto fix app.blasto --function price --reply reply.json --json`
- `model` — A model request failed or was not configured.
  Example: `blasto suggest-tests app.blasto --function price --configured --json`
- `isolation` — The isolated Docker test environment is not ready.
  Example: `blasto test app.blasto --isolate --json`
- `map` — A project map lookup failed.
  Example: `blasto map examples/shopping --find missing --json`
- `save` — A new output file could not be saved.
  Example: `blasto check guests.blasto --json --suggest --save-as fixed.blasto`
- `hidden_tests` — Hidden tests are missing or invalid.
  Example: `blasto fix app.blasto --function price --reply reply.json --hidden-tests hidden.tests --json`
- `extra_tests` — An extra tests file is missing or invalid.
  Example: `blasto test app.blasto --extra-tests extra.tests --json`
