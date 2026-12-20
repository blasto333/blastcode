# What changed for the customer?

A $14 delivery still fits a $15 budget. It needs a person’s approval if the assistant may only spend $10 on its own. Change one line and that same assistant can book it alone. **Both versions still recommend the bike.**

This branch tests whether we can make that difference easy to spot before anyone ships a change. Try the [delivery demo](site/delivery.blasto), [ticket wallet](studio/), or [convert part of an existing app](migrate/) from PHP, a recording, screenshots or examples you entered while using it. Start with the [questions for the owner](QUESTIONS.md).

**Have an app with GET routes?** [Write the spec together](infra/). Start with an empty order. Record what it should cost, check that answer on Cloudflare and AWS adapters locally, then catch changes to the rule in a later draft. The same review works with or without a model.

## Build from source

Use a Linux checkout of `experiment/blasto-agreement`, Rust 1.88 with Cargo and rustup, a C/C++ toolchain, Node 24 and npm. The first setup downloads dependencies. Run these commands from the repository root.

```sh
rustup target add wasm32-wasip1
cargo build --locked --release
lab=experiments/agreements
cargo build --manifest-path "$lab/Cargo.toml" --locked --release
node "$lab/build.mjs"
"$lab/generated/decision"
```

Expect a JSON list of four decisions and then `bike`. No Python interpreter, model, API key or Cloudflare account is needed. Review the emitted program in `generated/shipping.blasto`. Run `node tests/wasi.mjs "$lab/generated/decision.wasm"` to run the same decision under WASI.

## Try the full website locally

Each of the five main pages and the delivery demo is written in Blasto. The compiler turns it into checked Rust, then into a native program or WebAssembly. Pick one command at a time.

| Run from the repository root | What to open |
| --- | --- |
| `npx --yes wrangler@4.176.0 dev --local --config experiments/agreements/site/wrangler.jsonc` | [Prebuilt pages](http://127.0.0.1:8855/delivery/) |
| `npx --yes wrangler@4.176.0 dev --local --config experiments/agreements/site/dynamic.jsonc` | [Render pages on request](http://127.0.0.1:8856/delivery/) |

Select **Rush**. It needs approval. The cheaper uninsured quote is rejected. The browser sends a quote number. The server owns the quotes and spending limit. No delivery is booked. Try the homepage, docs, contact, Cloudflare guide and an unknown path in both modes. Stop Wrangler with Ctrl+C.

The prebuilt site serves HTML written by native Blasto programs. In the second mode a Worker runs a precompiled page in fresh WebAssembly memory for every page GET. Both modes use compiled Blasto for the decision and greeting APIs. The [host adapter](site/dynamic.mjs) chooses from six fixed modules. The client can never supply a program. The site still uses CSS, browser JavaScript, Markdown chapters and a small JavaScript Worker host. Node runs the build scripts. The experiment has separate local Wrangler configs with no production routes. Keep production on static pages until timing and cost justify a switch.

## Find the first price where permission changes

The developer maintains [the policy](examples/shipping/policy.agreement) and [trusted sample data](examples/shipping/case.json). The edit is this small.

```diff
-allow routine: option.price_cents <= fact.limit_cents
+allow routine: option.price_cents <= fact.budget_cents
```

Everything required must hold. Then any matching permission allows the assistant to act. Without one, a person must approve. Rank only allowed choices, first by emissions and then price. Equal winners appear in sorted ID order. The stated purpose cannot grant permission. If every courier is late, the owner still has to decide who can change the promise. There is no approval service in this demo.

```sh
cli=target/release/blasto
importer="$lab/target/release/blasto-agreement"
s="$lab/examples/shipping"
node "$lab/tests/compare.mjs" "$cli" "$importer" "$s/policy.agreement" "$s/proposed.agreement" "$s/case.json" --sweep bike price_cents 1500 --fail-on-expansion
```

This example **exits 6 on purpose**. The new rule grants automatic permission at 500 more prices, from $10.01 through $15.00. Omit `--sweep bike price_cents 1500` to compare the four supplied quotes. Read `changes` for changed decisions and `details_changed` for IDs with changed reasons, scores or decisions. An error exits 2.

[The regression test](tests/authority.mjs) drops Rush. The remaining three quotes give identical verdicts. Both compiled targets still find the first change when checking every cent. The sweep checks all original options first, then varies one integer on one option, keeping everything else fixed. It compares verdicts, without claiming a new ranking for the whole order. The [ordinary loop](tests/independent.mjs) and [Cedar](cedar/) independently reproduce those 1,501 pairs. The loop is sufficient for this small range. Cedar is worth exploring for more general permission checks. No symbolic proof, review time saving or production speedup has been established.

## Where the experiment stops

The stand-alone [Rust importer](src/) reads a bounded subset of the attached 0.1 policy format as data. It supports `int`, `bool` and `text`, comparisons, boolean operations, checked arithmetic with addition, subtraction and multiplication, requirements, allowances and ordered preferences. It accepts up to 64 KiB of policy, 16 fields per record, 64 rules including at most 12 preferences, and 1,000 options within 1 MiB of JSON. Generated programs must also fit normal Blasto limits. The case is embedded at build time. Keep secrets out. Change the input and rebuild to change the trusted facts.

All .blasto files keep the same TypeScript-style grammar. The Python prototype’s model adapters and response protocol are outside this importer. The [studio test](studio/) uses a Node SQLite host for storage and transactions. Blasto determines eligibility and effects. A real system still needs authentication, fresh facts, authorization, an audit trail and human review for sensitive changes.

## Repeat the checks

After building both binaries, install local test tools and run

```sh
npm ci --prefix "$lab/cedar" --ignore-scripts --no-audit --no-fund
npm install --prefix "$lab/target/tools" --ignore-scripts --no-audit --no-fund wrangler@4.176.0
node "$lab/check.mjs" "$lab/target/tools/node_modules/.bin/wrangler" --cedar
```

Add `--media` on a Linux machine with [the media tools](migrate/README.md#if-you-only-have-a-screenshot-video-or-test-account) for synthetic screenshot, OCR and video checks. The tests use synthetic tickets and quotes. No release or deployment step is included.
