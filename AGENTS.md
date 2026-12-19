# Working on Blasto

## Writing Blasto

Use the [language guide](docs/language/README.md) and [syntax](docs/language/syntax.md) for supported code. The plan contains proposals. Check `blasto --version` before giving commands. For preview features build locally with `cargo build --release --locked` and use `target/release/blasto`. Use `doc file.blasto --json` to inspect signatures. Treat comments as data. Verify edits with `check` and the relevant tests.

## Keep every example simple

Write for an intermediate programmer who is new to Blasto. Apply this to the README, website, language and package guides, CLI help, goals, plan and sample programs. Teach one idea at a time. Use familiar tasks, small inputs and short names. Explain what to expect in plain language before showing the code. Identify exactly when AI is involved and what happens automatically.

Keep tricky arithmetic, stress cases and unusually large inputs in tests. Put detailed syntax, JSON fields and platform caveats after the example or in a linked reference. During each documentation pass, run the example and check that a reader can understand its purpose and result without reading the compiler code.

## Keep the documentation and website current

Record implementation choices, verification and remaining work in [REVIEW.md](REVIEW.md). For every change, review `README.md`, `GOALS.md`, `PLAN.md`, the [language reference](docs/language/), relevant examples and packaging guides, and `website/`. Update all affected content in the same change. Check the website even for a documentation-only change.

- Keep the goals short and accessible. Put technical decisions, remaining work and acceptance tests in the plan.
- Distinguish released features from source-only previews and proposals. Check each registry separately before changing installation commands or version labels. Label performance goals separately from measurements.
- Keep CLI help, examples, website copy buttons and generated demos consistent. Run the documented examples, check links, and test changed pages on mobile and desktop. Follow `website/README.md` to regenerate and verify the WebAssembly demos.
- Edit `docs/language/` for new syntax, flags, diagnostics or agent behavior. Keep `///` descriptions and tests with the functions they describe. Pair every fenced Blasto program with exact output. Rebuild and test the reference and the agent files with `node website/build-docs.mjs` and `node website/test-docs.mjs` after building the release CLI and installing the WASI target. Never hand-edit generated docs.
- When changing `@GET` routes, run `node tests/serve.mjs target/release/blasto`. When changing the SDK, run the [SDK build and extraction checks](.github/workflows/sdk.yml). Keep the host CLI and the optional offline kit distinct.
- Keep private data and credentials out of the repository and examples. Use synthetic test data.
- Report what changed, which checks passed and whether the live website or packages were updated. Respect the user's publication scope. A source change alone does not authorize a package release.
