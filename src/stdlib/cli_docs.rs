//! Structured CLI reference for `blasto doc --cli` and `--reference`.
//! Keep `command` and `summary` stable. Extra fields are additive.
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct FlagDoc {
    pub name: &'static str,
    pub description: &'static str,
}

#[derive(Serialize)]
pub(super) struct CliDoc {
    pub command: &'static str,
    pub summary: &'static str,
    pub category: &'static str,
    pub flags: &'static [FlagDoc],
    pub examples: &'static [&'static str],
}

const fn flag(name: &'static str, description: &'static str) -> FlagDoc {
    FlagDoc { name, description }
}

pub(super) const CLI: &[CliDoc] = &[
    CliDoc {
        command: "blasto <file.blasto> [--release] [-- args...]",
        summary: "Compile and run an entry file.",
        category: "run",
        flags: &[
            flag("--release", "Build with release optimizations."),
            flag("-- args...", "Pass the remaining words to main."),
        ],
        examples: &["blasto examples/hello.blasto"],
    },
    CliDoc {
        command: "blasto run [file] [--release] [--save-as new-file] [-- args...]",
        summary: "Compile and run a program.",
        category: "run",
        flags: &[
            flag("--release", "Build with release optimizations."),
            flag("--save-as", "Save the native program to a new file."),
            flag("-- args...", "Pass the remaining words to main."),
        ],
        examples: &[
            "blasto run examples/hello.blasto",
            "blasto run examples/hello.blasto --release",
        ],
    },
    CliDoc {
        command: "blasto check [file] [--json]",
        summary: "Parse and type-check without running.",
        category: "check",
        flags: &[
            flag("--json", "Print a JSON result."),
            flag("--suggest", "Show possible edits for a type mistake."),
            flag("--save-as", "Save a type-checked copy of a suggested edit."),
            flag("--expect-get", "Require a public @GET path. Repeat for each path."),
        ],
        examples: &[
            "blasto check examples/hello.blasto --json",
            "blasto check examples/hello.blasto --json --suggest",
        ],
    },
    CliDoc {
        command: "blasto check [file] --json --suggest [--save-as new.blasto]",
        summary: "Show possible edits. Optionally save a type-checked copy without running it.",
        category: "check",
        flags: &[
            flag("--json", "Print a JSON result."),
            flag("--suggest", "Show possible edits for a type mistake."),
            flag("--save-as", "Save a type-checked copy without replacing the original."),
        ],
        examples: &["blasto check guests.blasto --json --suggest --save-as fixed.blasto"],
    },
    CliDoc {
        command: "blasto test [file] [--coverage] [--json] [--release] [--target wasm32-wasip1] [--doc]",
        summary: "Run tests. --doc runs examples in comments.",
        category: "test",
        flags: &[
            flag("--coverage", "Show which helpers the tests called."),
            flag("--json", "Print a JSON result."),
            flag("--release", "Build with release optimizations."),
            flag("--target", "Run tests for a target such as wasm32-wasip1."),
            flag("--doc", "Run only examples in /// comments."),
            flag("--isolate", "Run tests in local Docker with the Linux SDK."),
            flag("--extra-tests", "Also run examples from a .tests file."),
        ],
        examples: &[
            "blasto test examples/hello.blasto",
            "blasto test examples/hello.blasto --coverage --json",
            "blasto test tickets.blasto --doc",
        ],
    },
    CliDoc {
        command: "blasto doc [file] [--json]",
        summary: "Show interfaces, signatures and /// comments.",
        category: "docs",
        flags: &[flag("--json", "Print signatures as JSON.")],
        examples: &["blasto doc examples/hello.blasto --json"],
    },
    CliDoc {
        command: "blasto doc --agent [--json]",
        summary: "Print the short Blasto guide for coding agents.",
        category: "docs",
        flags: &[
            flag("--agent", "Print the short writing guide."),
            flag("--agent=examples", "Print four short programs."),
            flag("--agent=text", "Show examples for working with text."),
            flag("--agent=read", "Show how to predict printed lines from named inputs."),
            flag("--json", "Print the guide as JSON."),
        ],
        examples: &["blasto doc --agent", "blasto doc --agent=examples --json"],
    },
    CliDoc {
        command: "blasto doc --read-prompt <file.blasto> --json [-- args...]",
        summary: "Print the reading guide, full source and named inputs locally.",
        category: "docs",
        flags: &[
            flag("--read-prompt", "Build a local reading prompt. No model call."),
            flag("--json", "Required. Print the prompt as JSON."),
        ],
        examples: &["blasto doc --read-prompt examples/hello.blasto --json"],
    },
    CliDoc {
        command: "blasto doc --builtins [--json]",
        summary: "List library functions and examples offline.",
        category: "docs",
        flags: &[
            flag("--builtins", "List built-in functions."),
            flag("--json", "Print the builtins catalog as JSON."),
        ],
        examples: &["blasto doc --builtins --json"],
    },
    CliDoc {
        command: "blasto doc --stdlib [--json]",
        summary: "List blasto:* modules, signatures and targets.",
        category: "docs",
        flags: &[
            flag("--stdlib", "List standard library modules."),
            flag("--json", "Print the stdlib catalog as JSON."),
        ],
        examples: &["blasto doc --stdlib --json"],
    },
    CliDoc {
        command: "blasto doc --cli [--json]",
        summary: "List compiler commands and flags.",
        category: "docs",
        flags: &[
            flag("--cli", "List compiler commands."),
            flag("--json", "Print the CLI catalog as JSON."),
        ],
        examples: &["blasto doc --cli --json"],
    },
    CliDoc {
        command: "blasto doc --errors [--json]",
        summary: "List JSON error codes.",
        category: "docs",
        flags: &[
            flag("--errors", "List JSON error codes."),
            flag("--json", "Print the error catalog as JSON."),
        ],
        examples: &["blasto doc --errors --json"],
    },
    CliDoc {
        command: "blasto doc --reference [--json]",
        summary: "Print builtins, stdlib, CLI and errors together.",
        category: "docs",
        flags: &[
            flag("--reference", "Print the combined catalog."),
            flag("--json", "Print the combined catalog as JSON."),
        ],
        examples: &["blasto doc --reference --json"],
    },
    CliDoc {
        command: "blasto doc [file] --affected name [--json]",
        summary: "Find callers, routes and tests that may use a function.",
        category: "docs",
        flags: &[
            flag("--affected", "Name the function to trace."),
            flag("--json", "Print the callers as JSON."),
        ],
        examples: &["blasto doc examples/tickets.blasto --affected seats"],
    },
    CliDoc {
        command: "blasto doc [file] --openapi",
        summary: "Describe @GET routes in OpenAPI 3.1 JSON.",
        category: "docs",
        flags: &[flag("--openapi", "Print OpenAPI 3.1 JSON for @GET routes.")],
        examples: &["blasto doc examples/web.blasto --openapi"],
    },
    CliDoc {
        command: "blasto build [file] [--release] [-o path] [--emit=bin|asm|rust|server|cgi|worker]",
        summary: "Build a native program, listing, server, CGI or Worker.",
        category: "build",
        flags: &[
            flag("--release", "Build with release optimizations."),
            flag("-o", "Write the output to this path."),
            flag("--emit=bin", "Build a native program. This is the default."),
            flag("--emit=asm", "Write an assembly listing."),
            flag("--emit=rust", "Write the generated Rust source."),
            flag("--emit=server", "Build a standalone HTTP server."),
            flag("--emit=cgi", "Build a CGI program."),
            flag("--emit=worker", "Build a Cloudflare Worker folder."),
            flag("--target", "Cross-compile for a Rust target triple."),
            flag("--expect-get", "Require a public @GET path on server, CGI or Worker builds."),
        ],
        examples: &[
            "blasto build examples/hello.blasto -o hello",
            "blasto build examples/hello.blasto --emit=asm",
            "blasto build examples/web.blasto --emit=server -o target/server",
        ],
    },
    CliDoc {
        command: "blasto build [file] --emit=browser --function name",
        summary: "Call one pure helper from JavaScript.",
        category: "build",
        flags: &[
            flag("--emit=browser", "Build a browser module."),
            flag("--function", "Name the pure helper JavaScript can call."),
            flag("--public-get", "Select a self-contained @GET handler."),
            flag("--release", "Build with release optimizations."),
            flag("-o", "Write the browser files to this directory."),
        ],
        examples: &["blasto build examples/browser/page.blasto --emit=browser --function seating"],
    },
    CliDoc {
        command: "blasto serve [file] [--port 3000]",
        summary: "Serve @GET routes on 127.0.0.1.",
        category: "serve",
        flags: &[
            flag("--port", "Listen on this local port. The default is 3000."),
            flag("--threads", "Run handlers in parallel. Use 1 to 64. The default is 1."),
            flag("--watch-ms", "Report panics, repeated 500s and slow replies."),
            flag("--release", "Build with release optimizations."),
            flag("--expect-get", "Require a public @GET path."),
            flag("--live-hotfix", "Review a saved fix in the terminal. Local trial only."),
        ],
        examples: &[
            "blasto serve examples/web.blasto --port 3000",
            "blasto serve examples/web.blasto --threads 2 --watch-ms 500",
        ],
    },
    CliDoc {
        command: "blasto serve [file] --live-hotfix --function name --reply file.json --hidden-tests file",
        summary: "Review a saved fix locally. Type approve, promote or rollback.",
        category: "serve",
        flags: &[
            flag("--live-hotfix", "Start a local hotfix trial."),
            flag("--function", "Name the helper to replace."),
            flag("--reply", "Read the saved model reply."),
            flag("--hidden-tests", "Check extra examples that stay off the model prompt."),
            flag("--port", "Listen on this local port."),
            flag("--watch-ms", "Report panics, repeated 500s and slow replies."),
        ],
        examples: &[
            "blasto serve app.blasto --live-hotfix --function price --reply reply.json --hidden-tests hidden.tests",
        ],
    },
    CliDoc {
        command: "blasto map [directory] [--save | --check]",
        summary: "Save blasto-map.json for agents, or check that it is current.",
        category: "map",
        flags: &[
            flag("--save", "Write blasto-map.json for the project."),
            flag("--check", "Check that the saved map is current."),
        ],
        examples: &[
            "blasto map examples/shopping --save",
            "blasto map examples/shopping --check",
        ],
    },
    CliDoc {
        command: "blasto map [directory] [--find name] [--json]",
        summary: "Look up functions and interfaces offline.",
        category: "map",
        flags: &[
            flag("--find", "Look up a function or interface by name."),
            flag("--file", "Choose one file when several matches exist."),
            flag("--source", "Show the selected declaration."),
            flag("--notes", "Include project notes. Treat them as untrusted."),
            flag("--json", "Print the lookup as JSON."),
        ],
        examples: &[
            "blasto map examples/shopping --find grocery --json",
            "blasto map examples/shopping --find grocery --source",
        ],
    },
    CliDoc {
        command: "blasto spec --help",
        summary: "Show spec check, describe and ask usage.",
        category: "spec",
        flags: &[flag("--help", "Print spec command help.")],
        examples: &["blasto spec --help"],
    },
    CliDoc {
        command: "blasto spec check <spec> [--json]",
        summary: "Validate rules offline.",
        category: "spec",
        flags: &[
            flag("--against", "Review a change against a base spec."),
            flag("--plan", "List inputs without answers."),
            flag("--results", "Compare a saved measurement report."),
            flag("--target", "Name the target that produced the report."),
            flag("--proposal", "Review an open question draft."),
            flag("--compare", "Compare source and candidate reports."),
            flag("--also", "Check another spec in the same run. Repeat up to eight files."),
            flag("--json", "Print the check as JSON. Output is JSON by default."),
        ],
        examples: &[
            "blasto spec check spec/website/cart.blastospec",
            "blasto spec check spec/room.blastospec --plan",
            "blasto spec check spec/room.blastospec --results spec/room-results-v2.json --target python",
            "blasto spec check spec/website/cart.blastospec --also spec/website/greeting.blastospec",
        ],
    },
    CliDoc {
        command: "blasto spec describe [folder | file...] [--language name] [--out file] [--ai [claude|codex|saved]]",
        summary: "Describe the app offline by default. Add --ai to send the specs to an AI.",
        category: "spec",
        flags: &[
            flag("--language", "Choose the description language."),
            flag("--out", "Save the description to a new file."),
            flag("--ai", "Send the specs to Claude, Codex or the saved AI."),
        ],
        examples: &[
            "blasto spec describe spec/room.blastospec",
            "blasto spec describe spec --language es --out description.txt",
        ],
    },
    CliDoc {
        command: "blasto spec ask [folder | file...] question [--question text] [--language name] [--json]",
        summary: "Answer a question from the specs offline. Never calls a model.",
        category: "spec",
        flags: &[
            flag("--question", "Give the question as a flag instead of remaining words."),
            flag("--language", "Choose the answer language."),
            flag("--json", "Print the answer as JSON."),
        ],
        examples: &[
            "blasto spec ask spec/room.blastospec How many seats are left at the start?",
            "blasto spec ask spec --question \"How many seats are left?\" --json",
        ],
    },
    CliDoc {
        command: "blasto new <directory> [--template <name>]",
        summary: "Create a project with src/main.blasto.",
        category: "project",
        flags: &[flag("--template", "Start from a named starter such as api or worker.")],
        examples: &[
            "blasto new hello",
            "blasto new my-app --template api",
        ],
    },
    CliDoc {
        command: "blasto new --list-templates",
        summary: "List the embedded starter templates.",
        category: "project",
        flags: &[flag("--list-templates", "Print the starter names.")],
        examples: &["blasto new --list-templates"],
    },
    CliDoc {
        command: "blasto doctor",
        summary: "Check the native compiler and linker.",
        category: "project",
        flags: &[
            flag("--target=cloudflare-workers", "Check a Worker build of one file."),
            flag("--json", "Print the Worker doctor result as JSON."),
        ],
        examples: &[
            "blasto doctor",
            "blasto doctor --target=cloudflare-workers examples/hello.blasto --json",
        ],
    },
    CliDoc {
        command: "blasto doctor --target=cloudflare-workers <file.blasto> [--json]",
        summary: "Check that a file can build as a Cloudflare Worker.",
        category: "project",
        flags: &[
            flag("--target=cloudflare-workers", "Check Worker support for this file."),
            flag("--json", "Print the result as JSON."),
            flag("--expect-get", "Require a public @GET path."),
        ],
        examples: &["blasto doctor --target=cloudflare-workers examples/web.blasto --json"],
    },
    CliDoc {
        command: "blasto d1 migrate <db> --local",
        summary: "Create or check a local D1 table with Wrangler.",
        category: "d1",
        flags: &[
            flag("--local", "Use the local Wrangler database. Required."),
            flag("--persist-to", "Store state in this directory instead of .wrangler/state."),
        ],
        examples: &["blasto d1 migrate shop --local"],
    },
    CliDoc {
        command: "blasto d1 push <db> <key> --local",
        summary: "Save one JSON array of flat objects under a key.",
        category: "d1",
        flags: &[
            flag("--local", "Use the local Wrangler database. Required."),
            flag("--persist-to", "Store state in this directory instead of .wrangler/state."),
        ],
        examples: &["blasto d1 push shop items --local < posts.json"],
    },
    CliDoc {
        command: "blasto d1 pull <db> <key> --local",
        summary: "Read the JSON stored under a key.",
        category: "d1",
        flags: &[
            flag("--local", "Use the local Wrangler database. Required."),
            flag("--persist-to", "Store state in this directory instead of .wrangler/state."),
        ],
        examples: &["blasto d1 pull shop items --local > copy.json"],
    },
    CliDoc {
        command: "blasto d1 --help",
        summary: "Show local D1 migrate, push and pull usage.",
        category: "d1",
        flags: &[flag("--help", "Print D1 command help.")],
        examples: &["blasto d1 --help"],
    },
    CliDoc {
        command: "blasto diff <before.blasto> <after.blasto> [--only-body name] [--json]",
        summary: "Compare two programs and show what changed.",
        category: "review",
        flags: &[
            flag("--only-body", "Compare only the named function body."),
            flag("--json", "Print the comparison as JSON."),
        ],
        examples: &["blasto diff before.blasto after.blasto --json"],
    },
    CliDoc {
        command: "blasto import php <file.php> [--list | --function name] [--json]",
        summary: "List PHP functions or translate typed calculations without running PHP.",
        category: "import",
        flags: &[
            flag("--list", "List the PHP functions in the file."),
            flag("--function", "Translate one named function."),
            flag("--json", "Print the import result as JSON."),
        ],
        examples: &[
            "blasto import php examples/migration/tickets.php --list",
            "blasto import php examples/migration/tickets.php --function admission --json",
        ],
    },
    CliDoc {
        command: "blasto connect github",
        summary: "Sign in with GitHub CLI in your browser.",
        category: "connect",
        flags: &[],
        examples: &["blasto connect github"],
    },
    CliDoc {
        command: "blasto connect ai <provider> <model>",
        summary: "Save a model name without calling it.",
        category: "connect",
        flags: &[],
        examples: &["blasto connect ai ollama llama3.2"],
    },
    CliDoc {
        command: "blasto alerts --service name --handler name --revision COMMIT --queue DIR [--listen 4318 | --stdin]",
        summary: "Receive local alerts for a named service and handler.",
        category: "alerts",
        flags: &[
            flag("--service", "Name the service."),
            flag("--handler", "Name the handler."),
            flag("--revision", "Record the commit under review."),
            flag("--queue", "Use this private queue directory."),
            flag("--listen", "Listen on this loopback port. Needs BLASTO_ALERT_TOKEN."),
            flag("--stdin", "Read alerts from standard input."),
        ],
        examples: &[
            "blasto alerts --service shop --handler price --revision HEAD --queue /tmp/alerts --stdin",
        ],
    },
    CliDoc {
        command: "blasto lsp",
        summary: "Start the editor language server on standard input and output.",
        category: "editor",
        flags: &[flag("--stdio", "Use standard input and output. This is the default.")],
        examples: &["blasto lsp"],
    },
    CliDoc {
        command: "blasto explore <file> --function name [--against other.blasto] [--max N] [--expect 'call === value' [--save-as file.tests]] [--json]",
        summary: "Check a boolean rule or compare two helpers offline.",
        category: "repair",
        flags: &[
            flag("--function", "Name the helper to try."),
            flag("--against", "Compare with another file."),
            flag("--max", "Try inputs from 0 through N. Default 5, maximum 15."),
            flag("--expect", "Review one example call and expected value."),
            flag("--save-as", "Save the reviewed example in a new .tests file."),
            flag("--json", "Print the result as JSON."),
        ],
        examples: &["blasto explore examples/hello.blasto --function main --max 5 --json"],
    },
    CliDoc {
        command: "blasto suggest-tests <file> --function name [--configured | --reply file.json | --model name] [--json]",
        summary: "Suggest missing tests. The expected answer stays blank.",
        category: "repair",
        flags: &[
            flag("--function", "Name the helper to cover."),
            flag("--configured", "Use the saved AI choice."),
            flag("--reply", "Read a saved model reply."),
            flag("--model", "Ask a local model for ideas."),
            flag("--json", "Print the suggestion as JSON."),
        ],
        examples: &["blasto suggest-tests examples/hello.blasto --function main --json"],
    },
    CliDoc {
        command: "blasto fix [file] [--function name] (--configured | --model name | --reply file.json) [--hidden-tests file] [--apply | --isolate | --pr] [--json]",
        summary: "Propose a repair for one helper. Only --apply changes the file.",
        category: "repair",
        flags: &[
            flag("--function", "Name the helper to repair."),
            flag("--configured", "Use the saved AI choice."),
            flag("--model", "Ask a local model."),
            flag("--reply", "Read a saved model reply."),
            flag("--hidden-tests", "Check extra examples that stay off the prompt."),
            flag("--apply", "Write the checked repair to the file."),
            flag("--isolate", "Verify in local Docker."),
            flag("--pr", "Review a GitHub draft pull request in the terminal."),
            flag("--auto-pr", "Open a draft for a reproduced crash. Owner repositories only."),
            flag("--json", "Print the result as JSON."),
        ],
        examples: &["blasto fix examples/hello.blasto --function main --reply reply.json --json"],
    },
    CliDoc {
        command: "blasto generate [file] --function name [--configured | --reply file.json | --model name] [--hidden-tests file] [--isolate] [--json]",
        summary: "Fill a missing calculation marked ?body.",
        category: "repair",
        flags: &[
            flag("--function", "Name the helper with the missing body."),
            flag("--configured", "Use the saved AI choice."),
            flag("--reply", "Read a saved model reply."),
            flag("--model", "Ask a local model."),
            flag("--hidden-tests", "Check extra examples that stay off the prompt."),
            flag("--isolate", "Verify in local Docker."),
            flag("--json", "Print the result as JSON."),
        ],
        examples: &["blasto generate hole.blasto --function price --reply reply.json --json"],
    },
    CliDoc {
        command: "blasto propose <file.blasto> --function name --request report.json --model name [--provider ollama|openai] [--port N] [--json]",
        summary: "Ask one local model about a reviewed replay report.",
        category: "repair",
        flags: &[
            flag("--function", "Name the helper in the report."),
            flag("--request", "Read the reviewed replay report."),
            flag("--model", "Name the local model."),
            flag("--provider", "Use ollama or a local OpenAI-compatible server."),
            flag("--port", "Use this local model port."),
            flag("--json", "Print the proposal as JSON."),
        ],
        examples: &[
            "blasto propose app.blasto --function price --request report.json --model llama3.2 --json",
        ],
    },
    CliDoc {
        command: "blasto replay [file] --function name [--reply file.json] [--json] [--offline] [--isolate]",
        summary: "Reproduce a failure offline. Never edits the source.",
        category: "repair",
        flags: &[
            flag("--function", "Name the helper to replay."),
            flag("--reply", "Check a saved model reply."),
            flag("--json", "Print the report as JSON."),
            flag("--offline", "Stay offline. Replay is offline by default."),
            flag("--isolate", "Run in local Docker."),
        ],
        examples: &["blasto replay app.blasto --function price --json"],
    },
    CliDoc {
        command: "blasto --licenses",
        summary: "Show compiler and third-party licenses.",
        category: "help",
        flags: &[flag("--licenses", "Print license notices.")],
        examples: &["blasto --licenses"],
    },
    CliDoc {
        command: "blasto --help",
        summary: "Show compiler commands.",
        category: "help",
        flags: &[flag("--help", "Print compiler help.")],
        examples: &["blasto --help"],
    },
    CliDoc {
        command: "blasto --version",
        summary: "Show the compiler version.",
        category: "help",
        flags: &[flag("--version", "Print the compiler version.")],
        examples: &["blasto --version"],
    },
];
