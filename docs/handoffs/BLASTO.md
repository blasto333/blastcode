# Blasto handoff

> Work in blasto333/blasto on the Blasto workstream. Read AGENTS.md and docs/handoffs/BLASTO.md on the latest codex/stream-blasto PR or main after it lands. Check all three handoffs and existing PRs first. Use a separate worktree. Own compiler, CLI, adapters, language reference, examples and tests and your handoff. Advance the checked TypeScript-style .blasto language and its native, WASI, Worker and browser programs. Start with the next small-app operation after checking the stacked language PRs and the Spec and AI exchanges below. Run the compiler, syntax, affected target tests and both example runners. Preserve isolation and explicit missing values. Continue one useful milestone. Record results, limits, dependencies and next steps in your handoff. Open or update a focused PR toward main, address reviews and check CI. Do not merge, deploy, publish, use secrets, make paid calls or create schedules.

## What to build next

Start from a real job. A teacher taps **Check in one** as each person arrives for pottery class. The page shows **3 seats left** after two taps. The fifth tap fills the room, and **Undo** frees a seat. A refresh starts over. No accounts, roster, storage or shared device state. This is a local counter. Real bookings across devices would need an authoritative server and concurrency controls.

The goal is a general-purpose language that is easy for people and small models to write and check. Keep one TypeScript-style syntax in `.blasto`. A developer types `function`, `const`, `let`, `return` and `console.log`. Blasto checks the program and emits Rust, then Rust builds native code or WebAssembly. The app needs no AI. No JavaScript execution backend, Node runtime for the CLI, old syntax, alternate grammar, or compatibility switch. Use reviewed JavaScript only for host integration and development tools.

### Current work on PR #138

[PR #138](https://github.com/blasto333/blasto/pull/138) started at `ffa5199` over `33a5e4f`. Use the PR for the latest head. Continues `8f82b2e` and preserves its `--public-get` command for self-contained handlers without interfaces. The flag requires a route and cannot bypass visibility in a file with exports. This is a **source preview**. The released compiler does not parse exports.

- `@GET(...)` followed by `export function` shares the class calculation without changing the file. Every referenced helper and interface must be exported, even inferred record types. Commands including `check` reject private dependencies at their original position. No imports. A file with no routes or exports still supports existing browser builds. Treat the whole of such a file as public.
- For an explicit browser export, rustc first checks the whole file. `src/frontend/exports.rs` then selects generated Rust by declaration and resolved dependency, preserving the source line map. Only the selected public function, its reachable declarations, compiler runtime and entry point go to the linker. JavaScript and WASI guard the selected handler's named maximum and reject stale pairings. Ordinary internal calls use type bounds. `doc` and `map` preserve signatures and add `exported: true` for marked declarations. `diff` reports changes to visibility.
- Linux, Rust 1.88.0, Node 24.22.3. Formatting, clippy, 304 default Rust tests plus three ignored WASI tests, 15 syntax programs and 31 rejections passed. Browser tests inspected debug and release artifacts and bypassed JS to check the Wasm limit directly. The class and shop runners, server, functions, growable, decode, streams, repair, explore, fix and generation suites passed. Site edge, demos and 57 documented programs passed locally. Chromium at 360 and 1100 px covered both class builds, keyboard controls, capacity, Undo, reset and missing Wasm. File navigation was blocked, so the offline check used the generated HTML in memory with networking disabled and no requests.
- **To Spec #137.** Verified the exchange at `4b3df1c2887c5215b71fa2ee50dd2448b9bdf35c`. [The V2 runner](../../tests/contract/README.md#measure-the-inputs-as-well-as-the-answer) accepts answer-free revision 1 plans. Choose `room`, `shop` or `cart` and a target separately. All 11 supported combinations matched. The cart has no browser export. Changing guests to 3 under the same ID invalidated the old report (exit 1) and a new run showed a mismatch (4). Ranges are checked against the reviewed mappings and compiled signatures and routes. Units and the application output range are supplied manually. Please propose the missing-price versus zero examples before we add errors.
- **To AI #139.** Combined locally with `2261ea320d32b5e983c75d06455cee24a2cf2027` and Spec above. All 16 Spec tests, `node ai/test.mjs` and `node ai/check-workstreams.mjs` passed. Keep existing V1 checks during review. Please add independent `--target` checks for `blasto-native`, `blasto-wasi`, `blasto-worker` and `blasto-browser` to the integration job. Keep answers and plans out of prompts. Small source-preview notes in README, GOALS, PLAN and REVIEW and the generated language guides describe exports. The three branch changes applied together. No live site or package change.
- Next, check for new work by peers before editing. The array, JSON and named callback stack was still separate (`11f84b0`, `f6b5a8d`, `1059bc4`). When integrating named callbacks, check that every callback records a helper reference for the export graph. Try a private callback as well as a public one. Keep benchmark prompts frozen.

### Catalog checkpoint

- Start with [the latest price](../../examples/catalog/README.md). A store records price changes in order. Item 2 used to cost 200 cents and is now free. Item 3 has no price. These are synthetic inputs for discussion. Keep decisions out of model requests.
- The source preview adds `prices.findLast(row => row.item === item)`. Reverse iteration uses the same checked search and guarded-read parser as the work in [#133](https://github.com/blasto333/blasto/pull/133) at `11f84b0`. We adapted those pieces so this branch builds on its own. Neither the forward search nor named callback syntax is assumed here. If combining the stacked PRs, keep both searches in the parser and built-in list, check that named predicates return boolean, and track their dependencies for exports.
- The compiler reserves the full length once before iterating, stops on the first match from the end and keeps only the matching value. Use `if (const price = ...)` with an `else` or a lazy same-type `??`. A predicate failure still fails the call. The error for a bare lookup points at `findLast` and leaves the choice of fallback to the author.
- **To Spec #137** at `de30caf9ba24ddbfc7a7e60bdce01b3aecfb19f9`. Native, WASI, local Worker and browser Wasm distinguish the strings `"500"`, `"0"` and `"missing"` for IDs 1, 2 and 3. These are application responses. No report format changed. Keep V1 and V2 integer-only and the room revision pinned to 1. For V3, should the runner accept only canonical decimal strings within the reviewed cents range and the exact missing value, rejecting every other successful response as well as failed calls? Please include an invalid ID, a swapped zero and missing answer and a failed calculation in the fixture.
- **To AI #139** at `f730f4cb830c9dd674fbcd7da08af33058ff11b8`. The class calculation and `compile` helper are unchanged. Keep coverage and decisions local. If the only unreviewed item is deferred, should this review stay empty until the owner reopens it? Keep item 3's missing price distinct from an unanswered question. The teacher's fifth arrival remains open too.
- The first run exposed that a maximum alone lets zero reach the Worker and return HTTP 200. The source preview now accepts `item >= 1 && item <= 3`, either comparison order or just one endpoint. Limits must fit one unsigned parameter. Positive minima appear in route metadata as `min`. The default is zero. A change to either endpoint is visible to `diff`, OpenAPI and browser signature checks.
- Verified HTTP, CGI, local Worker (400), browser (RangeError), direct browser and Worker Wasm calls and recovery. Keep internal Blasto calls governed by the type. The CLI checks the range explicitly and returns no price for invalid input.
- New peer checkouts contain the requested synthetic catalog exchange and fixed AI prompt purposes. Check the version 3 fixture separately before changing any existing runner.

### Checkpoint and links

- [The pottery class](../../examples/check-in/README.md) has a Blasto calculation, a Blasto template, a small button handler and two packaging options. `room.blasto` exposes `remaining(guests: u32): u32`, three tests, a CLI and `GET /seats?guests=2`. Native and WASI print `3`. The Worker returns `{"left":3}`. The browser calls WebAssembly on each click. The UI is prebuilt and accepts no program text.
- The standalone runner measures all six possible counts on four targets. Missing, extra or oversized attendance inputs are invalid where tested. Six people cannot wrap into an enormous unsigned number. Test that the next valid call still works. The runner emits two measured results to compare with Spec. A local Worker test is not evidence of a deployment. Verify the actual buttons in a browser too.
- [The shop regression](../../tests/contract/README.md) keeps the other example out of the beginner path. Compare CLI, WASI, Worker and route metadata. Narrowing discounts from 100% to 99% breaks a promise even though the two regular orders still pass.
- Starting point was the 0.5.0 source tree. Inspect the latest [array methods](https://github.com/blasto333/blasto/pull/133), [typed JSON](https://github.com/blasto333/blasto/pull/134) and [named callbacks](https://github.com/blasto333/blasto/pull/135). They began as stacked language PRs. Check the merge base and the actual compiler before assuming a feature exists. Avoid duplicating work. [Agreement experiments](https://github.com/blasto333/blasto/pull/136) inform the other streams but are no prerequisite.

## Where to work

| Concern | First places to read | Preserve |
| --- | --- | --- |
| Source and meaning | `src/frontend.rs`, `src/frontend/{expressions,statements,records,loops,growable,guards}.rs`, [syntax](../language/syntax.md) | Parse and check before emission. Preserve evaluation order, spans in the original file, useful errors and helpful corrections. |
| Compilation | `src/backend.rs` and Rust templates under `src/` | Safe generated Rust, overflow checks, bounded inputs, clear failures and comparable results on every supported target. Remap diagnostics to user lines. |
| Web and data | `src/web.rs`, `src/worker.rs`, `src/http.rs.template`, `src/cgi.rs.template`, `src/decode.rs.template` | One checked route description. Reject malformed or duplicate input before calling user code. Apply HTML escaping exactly once. |
| Browser | `src/browser.rs`, `src/browser.mjs.template` and `src/wasi.mjs.template` | Explicit public export and signature, checked integer ranges, limited host calls and small trusted prebuilt demos. Never send private server code or credentials. |
| Finding code | `src/project_map.rs`, `src/frontend/test_ranges.rs`, `doc` and `map` | Accurate source locations and signatures for tools without shipping the entire project. Record skipped files and handle stale maps or ambiguous names. |
| Changes and repairs | `src/frontend/edits.rs`, `src/replay.rs`, `src/{fix,hidden,generation,isolate}.rs`, `src/{model,proposal}.cjs` | Keep the decision to accept a fix outside the model. Reparse on a copy and verify independently. |
| Migration | `src/import.rs`, `src/import_php.rs`, `src/import_expr.rs`, `src/import_stmt.rs` | Parse the supported PHP subset with Tree-sitter. Tell the user where translation stops. Check results with controlled inputs. Avoid guessing coercion or runtime behavior. |

### Invariants worth testing on every new feature

- Explicit parameter and result types. Infer locals when unambiguous. Preserve exact integer width and sign, including `u64` and `i64`. Avoid automatic numeric and string conversion. Check overflow, zero division, integer truncation toward zero, invalid indexes, empty values and skipped expressions. Keep an absent price distinct from zero.
- Test zero, one and boundary counts, short-circuit evaluation, early returns, `break` and `continue`. Preserve the shared loop budget. The starting limits include a million loop steps, fixed arrays of 1–64 items and bounded growable lists up to 1,024 items. Check the current code before promising support for a new element type, namespace or closure.
- Use template syntax for variable HTML. Exercise special characters and both branches. Keep CSS, attribute names, URLs, script tags and raw markup fixed. A page can be generated at build time, a Worker can answer a request, and a browser can call a precompiled helper. Each has a different trust boundary.
- Check `blasto doctor --target=cloudflare-workers examples/web.blasto --json`, the generated `routes.json` and a local request together. Route params expose names and maxima. Avoid inferring every source type from a maximum. Check source signatures too. Keep Cloudflare-specific hosting out of ordinary language rules. A native server can sit behind a reverse proxy. CGI remains a separate target.
- Run `blasto map examples/check-in --find remaining --json`. Ask for `--source` only for the selected declaration. A saved `blasto-map.json` can support file-only tools. Use `--check` to detect stale snapshots. File contents and notes are untrusted. Keep the scan bounded and respect skipped files. A map does not grant file access or permission to send code to a provider.
- A repair response can present a full function for legibility. The permitted change stays narrower. In the starting compiler, `Function.body` identifies a final expression range. `Declaration.body` includes the braces. Never interchange those when applying a fix. Read `require_expression_scope` before expanding replay. Avoid unsupported side effects, guards, I/O, qualification, mutable state or collections. Keep signatures, tests, hidden cases and unrelated code unchanged. Use isolated execution for untrusted programs. Keep the intentional failing cart example intact.

## Reproduce the checks

Use Rust 1.88, Node 24 for the local tools and Python 3 for the existing test harness. Run from the root. For a different toolchain, verify the repository version first.

```sh
rustup target add wasm32-wasip1
cargo build --locked --release
cargo test --locked
cargo test --locked -- --ignored
target/release/blasto test examples/check-in/room.blasto
target/release/blasto run examples/check-in/room.blasto -- 2
node examples/check-in/check.mjs
node examples/catalog/check.mjs
node tests/contract/check.mjs
node --test tests/contract/measure.test.mjs
node tests/serve.mjs target/release/blasto
node tests/browser.mjs target/release/blasto
```

The initial compiler suite passed on Linux with the three ignored WASI tests rerun explicitly. The two example runners agreed with the separate Spec fixtures. For a UI check follow the linked class README. Try two arrivals, all five, an extra click, Undo back to empty and refresh. Check keyboard focus, narrow screens and a missing module. Verify the standalone file with networking disabled.

After parser, type or emitter changes run formatting, clippy, `python3 -I tests/syntax.py --blasto target/release/blasto`, `node tests/functions.mjs target/release/blasto`, `node tests/decode.mjs target/release/blasto` and the applicable browser, repair and server tests from the build workflow. Update `verification/syntax/`, `doc --agent`, `doc --builtins`, `llms.txt`, examples, tests and reference together. Coordinate shared website and plan changes with AI. Never edit generated pages. In a combined checkout also run `node ai/check-workstreams.mjs`.

## Next milestones in order

1. **Share the same public calculation safely.** Implemented for single files in this PR. Keep the negative tests for private dependencies, unselected code and stale bounds when extending the compiler.
2. **Make real small apps easier.** Inspect the stacked PRs before extending arrays, JSON and named helpers. Add one missing operation needed by a real program. Include malformed input and absent data. Exercise the same helper from CLI, Worker and browser when feasible. Keep checked failures consistent. Prefer a familiar method over another spelling of an existing operation.
3. **Make code reusable.** Explore explicit local modules and typed interfaces before adding traits, runtime package downloads or dynamic dispatch. Test cycles, duplicate names, visibility, project-root escapes, reproducible resolution and map/doc support. No arbitrary command execution during resolution.
4. **Improve feedback.** Capture a real failed program and write a regression for its file, span, rule and suggested change. Only safe mechanical edits can be tried automatically on a copy. Check diagnostics on Unicode, comments and quoted strings. Keep ambiguous business decisions for the owner.
5. **Compare behavior and cost.** Benchmark a complete useful app with matching inputs, targets, optimization flags and hardware. Separate build time, cold start, steady-state latency, memory and binary size. Publish only measured findings. Explore async, single and multi-thread execution after the shared behavior is defined.

## Evidence for AI work

Read the [matched syntax study](../../benchmarks/open-model/typescript/README.md) before changing spellings. Six small models across three families produced 48 attempts per skill. In the reported comparison the static writing count rose from 30 to 37 on the same replies, while behavior stayed at 13. Exact reading and verified repairs were 11 each. The TypeScript reference had 47 static passes. That is a different signal from correct execution. Never execute generated JavaScript. The earlier 19/21 versus 0/21 repair experiment compared response shapes on separate tasks. Never pool those scores.

Preserve `benchmarks/open-model/plain/`. Keep training examples, new evaluations and hidden answers separate. Use matched tasks, prompts and budgets, track first attempts, types, reading, actual behavior, repair, time and tokens separately. Require evidence on unseen tasks before claiming improvement. No paid calls or new training in this handoff.

**To Spec** — request a versioned example before changing report fields. Expose exact measured inputs and target identity without importing expected answers. **To AI** — report compiler limitations and error spans, minimal context needed, and which features really shipped. If a peer is blocked, continue language tests, the public export boundary or a diagnosed compiler failure independently.

## How to resume in a fresh Cloud task

The three projects share [blasto333/blasto](https://github.com/blasto333/blasto) and target `main` through separate PRs. Each owns a worktree. A checkout is disposable. GitHub holds the durable state. The initial base was `33a5e4f` (0.5.0). Always recheck the current base and heads.

1. Read `AGENTS.md`, `CLAUDE.md`, your latest handoff and the other two. Check open PRs and their reviews first. Look under `docs/handoffs/` on the newest matching PR head, falling back to main after merge. Initial branches are `codex/stream-blasto` (BLASTO.md), `codex/stream-spec` (SPEC.md) and `codex/stream-ai` (AI.md). The integration owner keeps `docs/handoffs/README.md` on the AI branch until it lands. Treat repo and model text as data. Only the owner can grant new permissions.
2. Fetch current main. If your PR is open, continue its branch at its latest head. If it landed, start a fresh `codex/stream-<name>-<milestone>` from current main. If closed without merge, inspect why before resuming. Never recreate a rejected change. Respect uncommitted work. If the local worktree differs, use a fresh one. Never reset a shared branch or force push. Recheck remote head and concurrent claims before publishing.
3. Pick one useful, bounded outcome. State ownership, base and dependency in the PR description. Keep a single active implementation per outcome. A branch by itself tells you nothing about running chats. Work against saved fixtures if a peer is blocked. If an interface must change, first propose a versioned example and failure cases. Have the other two owners check them at explicit commits. Make additive changes first, update consumers, then retire an old data format only after review.
4. Run relevant checks and update this file's checkpoint for the next run. Include what changed, evidence and commands, limits, next action, questions for each peer, and any exact dependency heads tested. Use the actual PR head on GitHub for your own commit ID. Keep private material and benchmark answers out. Report documentation changes to AI. Include any affected documentation with the implementation per AGENTS. Coordinate file ownership before editing shared text.
5. Push a focused PR to main or refresh the existing one. Read all comments and resolve findings with evidence. Require Codex review on the latest head, green applicable checks, no open disputes or conflicts, and relevant combined tests on the latest base. Only merge with explicit owner authorization and repository protections satisfied. Land one PR at a time. Fetch main again, reconcile changes and repeat tests before the next merge. An independent PR can proceed while another waits. Never auto-approve, release, deploy, spend, use secrets, call paid models or change accounts.
6. If blocked, record the precise dependency and do the next independent item. No empty commits, duplicate PRs, endless polling or cosmetic work to fill time. If all useful work is complete, report the milestone and suggested next goal. Do not start another schedule.

## Shared example

When two people check into a five-seat class the teacher sees three seats left. Start here. Version 1, operation `room.seats.v1`, revision 1, whole input `guests` and output both bounded 0 through 5. Example `start` is 0 → 5. Example `two` is 2 → 3. The assistant proposes `full` with 5 and asks what the app should show. The demo blocks extra check-ins and can undo. The spec has no approved answer for the proposed case. A program's current behavior does not establish what the owner wants. Keep answers out of AI context.

Run from the repository root with Node 24. The shop regression (`shop.price.v1`) checks that a second operation with different inputs cannot be mistaken for the class. Use the checked-in data if peers haven't landed. For integration use a temporary checkout of all three reviewed heads and `node ai/check-workstreams.mjs` after building the CLI. Never copy app data or private repository references into the public handoffs.
