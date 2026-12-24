# Compiler commands

- `blasto <file.blasto> [--release] [-- args...]` — Compile and run an entry file.
  Category: run
  - `--release`: Build with release optimizations.
  - `-- args...`: Pass the remaining words to main.
  Example: `blasto examples/hello.blasto`
- `blasto run [file] [--release] [--save-as new-file] [-- args...]` — Compile and run a program.
  Category: run
  - `--release`: Build with release optimizations.
  - `--save-as`: Save the native program to a new file.
  - `-- args...`: Pass the remaining words to main.
  Example: `blasto run examples/hello.blasto`
  Example: `blasto run examples/hello.blasto --release`
- `blasto check [file] [--json]` — Parse and type-check without running.
  Category: check
  - `--json`: Print a JSON result.
  - `--suggest`: Show possible edits for a type mistake.
  - `--save-as`: Save a type-checked copy of a suggested edit.
  - `--expect-get`: Require a public @GET path. Repeat for each path.
  - `--pkg-cache`: Store downloaded packages in this folder.
  - `--pkg-offline`: Use only packages already in the cache and lockfile.
  Example: `blasto check examples/hello.blasto --json`
  Example: `blasto check examples/hello.blasto --json --suggest`
- `blasto check [file] --json --suggest [--save-as new.blasto]` — Show possible edits. Optionally save a type-checked copy without running it.
  Category: check
  - `--json`: Print a JSON result.
  - `--suggest`: Show possible edits for a type mistake.
  - `--save-as`: Save a type-checked copy without replacing the original.
  Example: `blasto check guests.blasto --json --suggest --save-as fixed.blasto`
- `blasto test [file] [--coverage] [--json] [--release] [--target wasm32-wasip1] [--doc]` — Run tests. --doc runs examples in comments.
  Category: test
  - `--coverage`: Show which helpers the tests called.
  - `--json`: Print a JSON result.
  - `--release`: Build with release optimizations.
  - `--target`: Run tests for a target such as wasm32-wasip1.
  - `--doc`: Run only examples in /// comments.
  - `--isolate`: Run tests in local Docker with the Linux SDK.
  - `--extra-tests`: Also run examples from a .tests file.
  Example: `blasto test examples/hello.blasto`
  Example: `blasto test examples/hello.blasto --coverage --json`
  Example: `blasto test tickets.blasto --doc`
- `blasto doc [file] [--json]` — Show interfaces, signatures and /// comments.
  Category: docs
  - `--json`: Print signatures as JSON.
  Example: `blasto doc examples/hello.blasto --json`
- `blasto doc --agent [--json]` — Print the short Blasto guide for coding agents.
  Category: docs
  - `--agent`: Print the short writing guide.
  - `--agent=examples`: Print four short programs.
  - `--agent=text`: Show examples for working with text.
  - `--agent=read`: Show how to predict printed lines from named inputs.
  - `--json`: Print the guide as JSON.
  Example: `blasto doc --agent`
  Example: `blasto doc --agent=examples --json`
- `blasto doc --read-prompt <file.blasto> --json [-- args...]` — Print the reading guide, full source and named inputs locally.
  Category: docs
  - `--read-prompt`: Build a local reading prompt. No model call.
  - `--json`: Required. Print the prompt as JSON.
  Example: `blasto doc --read-prompt examples/hello.blasto --json`
- `blasto doc --builtins [--json]` — List library functions and examples offline.
  Category: docs
  - `--builtins`: List built-in functions.
  - `--json`: Print the builtins catalog as JSON.
  Example: `blasto doc --builtins --json`
- `blasto doc --stdlib [--json]` — List blasto:* modules, signatures and targets.
  Category: docs
  - `--stdlib`: List standard library modules.
  - `--json`: Print the stdlib catalog as JSON.
  Example: `blasto doc --stdlib --json`
- `blasto doc --cli [--json]` — List compiler commands and flags.
  Category: docs
  - `--cli`: List compiler commands.
  - `--json`: Print the CLI catalog as JSON.
  Example: `blasto doc --cli --json`
- `blasto doc --errors [--json]` — List JSON error codes.
  Category: docs
  - `--errors`: List JSON error codes.
  - `--json`: Print the error catalog as JSON.
  Example: `blasto doc --errors --json`
- `blasto doc --reference [--json]` — Print builtins, stdlib, CLI and errors together.
  Category: docs
  - `--reference`: Print the combined catalog.
  - `--json`: Print the combined catalog as JSON.
  Example: `blasto doc --reference --json`
- `blasto doc [file] --affected name [--json]` — Find callers, routes and tests that may use a function.
  Category: docs
  - `--affected`: Name the function to trace.
  - `--json`: Print the callers as JSON.
  Example: `blasto doc examples/tickets.blasto --affected seats`
- `blasto doc [file] --openapi` — Describe @GET routes in OpenAPI 3.1 JSON.
  Category: docs
  - `--openapi`: Print OpenAPI 3.1 JSON for @GET routes.
  Example: `blasto doc examples/web.blasto --openapi`
- `blasto build [file] [--release] [-o path] [--emit=bin|asm|rust|server|cgi|worker]` — Build a native program, listing, server, CGI or Worker.
  Category: build
  - `--release`: Build with release optimizations.
  - `-o`: Write the output to this path.
  - `--emit=bin`: Build a native program. This is the default.
  - `--emit=asm`: Write an assembly listing.
  - `--emit=rust`: Write the generated Rust source.
  - `--emit=server`: Build a standalone HTTP server.
  - `--emit=cgi`: Build a CGI program.
  - `--emit=worker`: Build a Cloudflare Worker folder.
  - `--target`: Cross-compile for a Rust target triple.
  - `--expect-get`: Require a public @GET path on server, CGI or Worker builds.
  Example: `blasto build examples/hello.blasto -o hello`
  Example: `blasto build examples/hello.blasto --emit=asm`
  Example: `blasto build examples/web.blasto --emit=server -o target/server`
- `blasto build [file] --emit=browser --function name` — Call one pure helper from JavaScript.
  Category: build
  - `--emit=browser`: Build a browser module.
  - `--function`: Name the pure helper JavaScript can call.
  - `--public-get`: Select a self-contained @GET handler.
  - `--release`: Build with release optimizations.
  - `-o`: Write the browser files to this directory.
  Example: `blasto build examples/browser/page.blasto --emit=browser --function seating`
- `blasto serve [file] [--port 3000]` — Serve @GET routes on 127.0.0.1.
  Category: serve
  - `--port`: Listen on this local port. The default is 3000.
  - `--threads`: Run handlers in parallel. Use 1 to 64. The default is 1.
  - `--watch-ms`: Report panics, repeated 500s and slow replies.
  - `--release`: Build with release optimizations.
  - `--expect-get`: Require a public @GET path.
  - `--live-hotfix`: Review a saved fix in the terminal. Local trial only.
  Example: `blasto serve examples/web.blasto --port 3000`
  Example: `blasto serve examples/web.blasto --threads 2 --watch-ms 500`
- `blasto serve [file] --live-hotfix --function name --reply file.json --hidden-tests file` — Review a saved fix locally. Type approve, promote or rollback.
  Category: serve
  - `--live-hotfix`: Start a local hotfix trial.
  - `--function`: Name the helper to replace.
  - `--reply`: Read the saved model reply.
  - `--hidden-tests`: Check extra examples that stay off the model prompt.
  - `--port`: Listen on this local port.
  - `--watch-ms`: Report panics, repeated 500s and slow replies.
  Example: `blasto serve app.blasto --live-hotfix --function price --reply reply.json --hidden-tests hidden.tests`
- `blasto map [directory] [--save | --check]` — Save blasto-map.json for agents, or check that it is current.
  Category: map
  - `--save`: Write blasto-map.json for the project.
  - `--check`: Check that the saved map is current.
  Example: `blasto map examples/shopping --save`
  Example: `blasto map examples/shopping --check`
- `blasto map [directory] [--find name] [--json]` — Look up functions and interfaces offline.
  Category: map
  - `--find`: Look up a function or interface by name.
  - `--file`: Choose one file when several matches exist.
  - `--source`: Show the selected declaration.
  - `--notes`: Include project notes. Treat them as untrusted.
  - `--json`: Print the lookup as JSON.
  Example: `blasto map examples/shopping --find grocery --json`
  Example: `blasto map examples/shopping --find grocery --source`
- `blasto spec --help` — Show spec check, describe and ask usage.
  Category: spec
  - `--help`: Print spec command help.
  Example: `blasto spec --help`
- `blasto spec check <spec> [--json]` — Validate rules offline.
  Category: spec
  - `--against`: Review a change against a base spec.
  - `--plan`: List inputs without answers.
  - `--results`: Compare a saved measurement report.
  - `--target`: Name the target that produced the report.
  - `--proposal`: Review an open question draft.
  - `--compare`: Compare source and candidate reports.
  - `--also`: Check another spec in the same run. Repeat up to eight files.
  - `--json`: Print the check as JSON. Output is JSON by default.
  Example: `blasto spec check spec/website/cart.blastospec`
  Example: `blasto spec check spec/room.blastospec --plan`
  Example: `blasto spec check spec/room.blastospec --results spec/room-results-v2.json --target python`
  Example: `blasto spec check spec/website/cart.blastospec --also spec/website/greeting.blastospec`
- `blasto spec describe [folder | file...] [--language name] [--out file] [--ai [claude|codex|saved]]` — Describe the app offline by default. Add --ai to send the specs to an AI.
  Category: spec
  - `--language`: Choose the description language.
  - `--out`: Save the description to a new file.
  - `--ai`: Send the specs to Claude, Codex or the saved AI.
  Example: `blasto spec describe spec/room.blastospec`
  Example: `blasto spec describe spec --language es --out description.txt`
- `blasto spec ask [folder | file...] question [--question text] [--language name] [--json]` — Answer a question from the specs offline. Never calls a model.
  Category: spec
  - `--question`: Give the question as a flag instead of remaining words.
  - `--language`: Choose the answer language.
  - `--json`: Print the answer as JSON.
  Example: `blasto spec ask spec/room.blastospec How many seats are left at the start?`
  Example: `blasto spec ask spec --question "How many seats are left?" --json`
- `blasto new <directory> [--template <name>]` — Create a project with src/main.blasto.
  Category: project
  - `--template`: Start from a named starter such as api or worker.
  Example: `blasto new hello`
  Example: `blasto new my-app --template api`
- `blasto new --list-templates` — List the embedded starter templates.
  Category: project
  - `--list-templates`: Print the starter names.
  Example: `blasto new --list-templates`
- `blasto doctor` — Check the native compiler and linker.
  Category: project
  - `--target=cloudflare-workers`: Check a Worker build of one file.
  - `--json`: Print the Worker doctor result as JSON.
  Example: `blasto doctor`
  Example: `blasto doctor --target=cloudflare-workers examples/hello.blasto --json`
- `blasto doctor --target=cloudflare-workers <file.blasto> [--json]` — Check that a file can build as a Cloudflare Worker.
  Category: project
  - `--target=cloudflare-workers`: Check Worker support for this file.
  - `--json`: Print the result as JSON.
  - `--expect-get`: Require a public @GET path.
  Example: `blasto doctor --target=cloudflare-workers examples/web.blasto --json`
- `blasto d1 migrate <db> --local` — Create or check a local D1 table with Wrangler.
  Category: d1
  - `--local`: Use the local Wrangler database. Required.
  - `--persist-to`: Store state in this directory instead of .wrangler/state.
  Example: `blasto d1 migrate shop --local`
- `blasto d1 push <db> <key> --local` — Save one JSON array of flat objects under a key.
  Category: d1
  - `--local`: Use the local Wrangler database. Required.
  - `--persist-to`: Store state in this directory instead of .wrangler/state.
  Example: `blasto d1 push shop items --local < posts.json`
- `blasto d1 pull <db> <key> --local` — Read the JSON stored under a key.
  Category: d1
  - `--local`: Use the local Wrangler database. Required.
  - `--persist-to`: Store state in this directory instead of .wrangler/state.
  Example: `blasto d1 pull shop items --local > copy.json`
- `blasto d1 --help` — Show local D1 migrate, push and pull usage.
  Category: d1
  - `--help`: Print D1 command help.
  Example: `blasto d1 --help`
- `blasto diff <before.blasto> <after.blasto> [--only-body name] [--json]` — Compare two programs and show what changed.
  Category: review
  - `--only-body`: Compare only the named function body.
  - `--json`: Print the comparison as JSON.
  Example: `blasto diff before.blasto after.blasto --json`
- `blasto import php <file.php> [--list | --function name] [--json]` — List PHP functions or translate typed calculations without running PHP.
  Category: import
  - `--list`: List the PHP functions in the file.
  - `--function`: Translate one named function.
  - `--json`: Print the import result as JSON.
  Example: `blasto import php examples/migration/tickets.php --list`
  Example: `blasto import php examples/migration/tickets.php --function admission --json`
- `blasto connect github` — Sign in with GitHub CLI in your browser.
  Category: connect
  Example: `blasto connect github`
- `blasto connect ai <provider> <model>` — Save a model name without calling it.
  Category: connect
  Example: `blasto connect ai ollama llama3.2`
- `blasto alerts --service name --handler name --revision COMMIT --queue DIR [--listen 4318 | --stdin]` — Receive local alerts for a named service and handler.
  Category: alerts
  - `--service`: Name the service.
  - `--handler`: Name the handler.
  - `--revision`: Record the commit under review.
  - `--queue`: Use this private queue directory.
  - `--listen`: Listen on this loopback port. Needs BLASTO_ALERT_TOKEN.
  - `--stdin`: Read alerts from standard input.
  Example: `blasto alerts --service shop --handler price --revision HEAD --queue /tmp/alerts --stdin`
- `blasto lsp` — Start the editor language server on standard input and output.
  Category: editor
  - `--stdio`: Use standard input and output. This is the default.
  Example: `blasto lsp`
- `blasto explore <file> --function name [--against other.blasto] [--max N] [--expect 'call === value' [--save-as file.tests]] [--json]` — Check a boolean rule or compare two helpers offline.
  Category: repair
  - `--function`: Name the helper to try.
  - `--against`: Compare with another file.
  - `--max`: Try inputs from 0 through N. Default 5, maximum 15.
  - `--expect`: Review one example call and expected value.
  - `--save-as`: Save the reviewed example in a new .tests file.
  - `--json`: Print the result as JSON.
  Example: `blasto explore examples/hello.blasto --function main --max 5 --json`
- `blasto suggest-tests <file> --function name [--configured | --reply file.json | --model name] [--json]` — Suggest missing tests. The expected answer stays blank.
  Category: repair
  - `--function`: Name the helper to cover.
  - `--configured`: Use the saved AI choice.
  - `--reply`: Read a saved model reply.
  - `--model`: Ask a local model for ideas.
  - `--json`: Print the suggestion as JSON.
  Example: `blasto suggest-tests examples/hello.blasto --function main --json`
- `blasto fix [file] [--function name] (--configured | --model name | --reply file.json) [--hidden-tests file] [--apply | --isolate | --pr] [--json]` — Propose a repair for one helper. Only --apply changes the file.
  Category: repair
  - `--function`: Name the helper to repair.
  - `--configured`: Use the saved AI choice.
  - `--model`: Ask a local model.
  - `--reply`: Read a saved model reply.
  - `--hidden-tests`: Check extra examples that stay off the prompt.
  - `--apply`: Write the checked repair to the file.
  - `--isolate`: Verify in local Docker.
  - `--pr`: Review a GitHub draft pull request in the terminal.
  - `--auto-pr`: Open a draft for a reproduced crash. Owner repositories only.
  - `--json`: Print the result as JSON.
  Example: `blasto fix examples/hello.blasto --function main --reply reply.json --json`
- `blasto generate [file] --function name [--configured | --reply file.json | --model name] [--hidden-tests file] [--isolate] [--json]` — Fill a missing calculation marked ?body.
  Category: repair
  - `--function`: Name the helper with the missing body.
  - `--configured`: Use the saved AI choice.
  - `--reply`: Read a saved model reply.
  - `--model`: Ask a local model.
  - `--hidden-tests`: Check extra examples that stay off the prompt.
  - `--isolate`: Verify in local Docker.
  - `--json`: Print the result as JSON.
  Example: `blasto generate hole.blasto --function price --reply reply.json --json`
- `blasto propose <file.blasto> --function name --request report.json --model name [--provider ollama|openai] [--port N] [--json]` — Ask one local model about a reviewed replay report.
  Category: repair
  - `--function`: Name the helper in the report.
  - `--request`: Read the reviewed replay report.
  - `--model`: Name the local model.
  - `--provider`: Use ollama or a local OpenAI-compatible server.
  - `--port`: Use this local model port.
  - `--json`: Print the proposal as JSON.
  Example: `blasto propose app.blasto --function price --request report.json --model llama3.2 --json`
- `blasto replay [file] --function name [--reply file.json] [--json] [--offline] [--isolate]` — Reproduce a failure offline. Never edits the source.
  Category: repair
  - `--function`: Name the helper to replay.
  - `--reply`: Check a saved model reply.
  - `--json`: Print the report as JSON.
  - `--offline`: Stay offline. Replay is offline by default.
  - `--isolate`: Run in local Docker.
  Example: `blasto replay app.blasto --function price --json`
- `blasto --licenses` — Show compiler and third-party licenses.
  Category: help
  - `--licenses`: Print license notices.
  Example: `blasto --licenses`
- `blasto --help` — Show compiler commands.
  Category: help
  - `--help`: Print compiler help.
  Example: `blasto --help`
- `blasto --version` — Show the compiler version.
  Category: help
  - `--version`: Print the compiler version.
  Example: `blasto --version`
