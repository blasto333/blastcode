# Blasto project instructions

@AGENTS.md

Use only TypeScript-style Blasto in `.blasto` files. Compile with the checked Rust frontend from this checkout. Keep [syntax tests](verification/syntax/) in sync and follow the [language rules](AGENTS.md#protect-existing-programs). Do not add a legacy parser, run generated JavaScript or mix benchmark examples into training.

Use a separate branch and PR for every change. Never push directly to `main`. Follow the [merge checklist](AGENTS.md#use-a-pull-request-for-every-change). Before any authorized merge, ensure Codex reviewed the latest commit, address every comment, resolve all review threads, clear outstanding change requests and conflicts, and wait for all applicable checks to pass. Leave the PR open if anything remains unsettled. Never bypass protections.

Follow [the parallel work rule](AGENTS.md#run-independent-work-in-parallel). Launch independent Cloud tasks and subagents when useful. If a task cannot start, give the owner a ready-to-paste prompt for each available piece of work and continue the rest. Report only confirmed starts.

Write for someone learning to program. Open the README and homepage with a benefit people can see. Use everyday words and save technical details for later. Show one familiar task, small inputs and the expected result. Explain the AI step explicitly. Move difficult logic and boundary cases to tests or a separate technical reference.

Follow the [Blasto template rules](AGENTS.md#use-the-template-syntax-in-blasto) in every `.blasto` file that generates HTML, including examples. Use `html.template` for variable text, conditions and repeated sections. Supply plain values and keep untrusted content out of tags, attributes, links, scripts and styles.

Follow the owner-only repair policy in AGENTS.md. Keep model calls opt-in, Auto PR limited to drafts and live hotfixes separately authorized. Require human approval for sensitive changes such as payments, sign-in and permissions.

Always keep the documentation and website current with the implementation. Follow the shared checklist in [AGENTS.md](AGENTS.md) for every change, including updates to `README.md`, `GOALS.md`, `PLAN.md`, `REVIEW.md`, [language docs](docs/language/), `///` comments, agent guides, examples and installation guides. The website source now lives in the private `blastoinc/website` repository. Clearly label source-only work and verify published versions before recommending installation commands.

Use the [self-hosting plan](docs/self-hosting.md) for adapter work. Label planned features clearly. Preserve the MIT compiler and keep commercial licensing out of user apps.

## BlastoSpec

Behavior rules live in the BlastoSpec files under [spec/](spec/), such as [spec/shop.blastospec](spec/shop.blastospec). BlastoSpec files use `.blastospec` by default, and `.json` spec files still work. When behavior changes, update the matching BlastoSpec. The coverage checks and their settings are described in [docs/blastospec-enforcement.md](docs/blastospec-enforcement.md).
