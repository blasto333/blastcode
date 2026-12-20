# Blasto ideas for a language that learns from mistakes

**What would it take for the next person to avoid a bug we already fixed?** Imagine a ticket app books three seats for three guests and forgets the guide. One person can fix the count. A better outcome is that the next developer sees the rule in the docs, the next agent finds a working example, and the next build catches the mistake if it comes back.

This is a design notebook for review. The [language guide](docs/language/) covers accepted syntax. The [plan](PLAN.md) tracks implementation. [Project goals](GOALS.md) explain the bigger picture.

[What works](#where-we-stand) · [Language](#a-small-language-that-can-grow) · [AI tools](#what-an-agent-should-be-able-to-ask) · [Restless notes](#notes-from-restless) · [Error sources](#where-errors-come-from) · [Safety](#who-can-do-what) · [Delivery](#what-to-build-and-measure)

## Where we stand

**Decision for this checkout.** Use TypeScript-style syntax for all Blasto programs. A single parser written in Rust reads `.blasto` files and generates safe Rust. Rust builds native programs or WebAssembly. The compiler needs no Node.js installation. [Build from source](README.md#install-from-source) to try it. Published 0.4.0 packages used the earlier syntax. This compiler has no compatibility mode.

[PR #117](https://github.com/blasto333/blasto/pull/117) found that familiar calls helped small models finish more programs. In [a new study](benchmarks/open-model/typescript/), supporting string addition helped six more answers compile. All six still failed some tests. An agent can pick familiar words and still put the wrong label on the wrong value. Show the expected output and let the compiler check an example.

| Stage | What that means |
| --- | --- |
| In this checkout | Typed functions, interfaces, arrays, tests, helper coverage, [generated docs and project lookup](docs/language/documentation.md), saved model replies, a browser test example and owner-controlled draft repairs. |
| With setup | A native server can report selected problems. A separate receiver can save a small alert. Sample adapters read selected cloud records. Real provider accounts still need field and permission checks. |
| Ready to test | [Array methods and loops](docs/language/syntax.md#check-each-price), checked numbers, early returns, examples as tests, related tests, change reports, small counterexamples, compiler suggestions, generated OpenAPI and a Cloudflare Workers check. |
| Design ideas | Multi-file imports, nested records, traits, exact money, general packages, a local agent server, automatic grouping of support questions, direct vendor sign-in and a managed receiver. |

**Our working definition of self-improvement** is that a verified lesson survives the original conversation. It might become a test, a clearer error, a better example, a smaller program or a reviewed code change. There is no requirement to train a model on customer data. Most finished apps should need no model to run.

## A small language that can grow

When adding a feature, start with how a TypeScript developer would write it. Keep one obvious spelling for common operations. Require booleans in conditions and explicit conversions between types. A first program should need one file. An agent should be able to ask the compiler about a symbol instead of guessing.

| Design idea | Everyday example | Test before adopting it |
| --- | --- | --- |
| Functions and local values | Give the number of seats a name with `const`. Use `let` for a running total. | Reassigning a fixed name fails at its source line. |
| Conditions and loops | Check that tickets are available and paid for. Walk through a cart with `for (const item of cart)`. | A skipped condition cannot trigger an error. An empty array does no work. A long loop has a clear limit. |
| Arrays and interfaces | [Give each product a name and price](examples/products.blasto), [pass a product to a helper](examples/tea.blasto), [edit the second carton of milk](examples/groceries.blasto) and [read a saved list](examples/reload.blasto). | Reject mixed element types, missing fields and out-of-range access. Check native and WebAssembly results. |
| [Single-file namespaces](examples/totals.blasto) in the latest source | `cart.total` and `invoice.total` make it clear which rule the caller uses. | Allow the same short name in both places. Resolve it without guessing or searching the whole machine. |
| Traits | Let a delivery company and an offline test double both implement one shipping quote operation. | Run one set of tests on both. Report a missing operation before execution. |
| Money | Three items at $4.99 cost $14.97. | Specify currency and rounding. Reject accidental mixing of currencies and check overflow. |
| Missing values and errors | A missing item should let checkout display “Item not found.” | Require the caller to handle a missing item. Distinguish missing, zero and an empty string. |
| Modules and packages | Share the same shipping code between a web app and a desktop app. | Pin package versions and permissions. A clean build works again from an offline cache. |

### Why namespaces and traits belong together

A **namespace** answers “where does this name belong?” An **interface** describes what information travels together. A proposed **trait** answers “what must this service be able to do?” A short program can ignore all three.

Here is how a checkout could work.

1. A cart holds products. A product has a name, a price and a quantity.
2. The shipping namespace defines a quote operation. Its input is a cart and its result is a delivery price or an error.
3. The real provider asks a carrier. A test provider always returns $5. Both satisfy the same trait.
4. A $20 cart with the test provider must total $25. The test uses no network. Another test checks what the app does when the carrier is unavailable.

Start with explicit names and implementations that the compiler can resolve ahead of time. Defer inheritance, automatic conversions, wildcard imports and overloaded operators until a real example justifies the extra rules. The source preview puts a prefix on each grouped helper, as in `function cart.total(books: u32): u32`. Visibility across files and how a caller selects a trait implementation remain open.

## What an agent should be able to ask

A good agent feature should also be useful to someone working without AI.

| Question | What Blasto should return | Guardrail |
| --- | --- | --- |
| What can I change? | One function, its signature, revision and the exact expression open for editing. | Reject stale replies, changed tests, new permissions and edits outside the agreed area. |
| Who uses it? | [Find direct and indirect callers, routes and tests](docs/language/documentation.md) in one file. The source preview reports line numbers. | Distinguish possible calls from calls observed during a test. Keep the full suite before merge. |
| What did we miss? | An uncovered helper or a few new inputs, such as two guests with no staff. | The owner supplies expected answers. The current implementation might be wrong. |
| Can you show the bug? | The smallest failing input found in a stated search range, plus an example to keep. | Include the range and what was checked. A clean sample cannot prove every case. |
| Which fix is right? | A small input where two passing candidates disagree. | Present both answers. Ask the owner when the business rule is unclear. |
| What must always be true? | Try a simple rule across small combinations, such as charging zero for an empty cart. | Report errors, timeouts and target differences separately from a failed rule. |
| Did this change anything else? | A before-and-after view of signatures, test edits, routes, input limits and the changed calculation. | State what the compiler can see. A source comparison alone cannot establish every effect of a dependency. |
| Can I replay it? | A small, invented example, the exact source revision, a saved suggestion and commands to repeat the check offline. | Keep secrets, customer data and hidden tests out of the model request and public report. |
| Can I trust the example? | Run an explicitly marked example in the docs as a test. | Ordinary prose stays data. Documentation should never quietly issue commands. |
| Can it be faster? | Compare two correct solutions on the same workload and machine. | Report compile time, execution, memory and model cost separately. An example target is a goal until measured. |

### What we learned from Rattle

In [Rattle’s list example](https://github.com/anthropics/rattle#overview), the caller proves an item exists before reading it. The [research project](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md) spells out what it trusts. The useful question for Blasto is which promise a suggested fix has to keep.

Our [empty-cart rule](docs/language/syntax.md#test-a-rule-across-several-prices) now lives next to the code in the source preview. A person chooses the prices and the answer. A model can suggest a new calculation. It cannot change that rule through the repair command. Blasto reports each failing price. Passing every selected price leaves other prices open.

### Two passing fixes, one missing rule

A tour has one guide. Today we only test bookings with one or more guests. Two fixes pass. One always counts the guide. The other counts the guide only if a guest booked.

Ask **“If nobody books, does the guide still need a seat?”** One version says one. The other says zero. This is a better review question than “approve this patch?” The owner chooses the rule, Blasto records a test, and both versions run again. If the answer depends on the tour, make that information explicit.

For AI-assisted generation, keep the existing [missing calculation](docs/language/generation.md) approach. An agent may fill one approved gap and show its evidence. Do not allow a model to rewrite the test that told us the expected answer.

### What a repair should show

- **What happened** — three seats were booked for four people.
- **How to repeat it** — a test with three guests and one guide, using invented values.
- **What changed** — the seat count now includes staff.
- **How we checked it** — original tests, a separate example the model never saw, native and WebAssembly results, then the browser check if that is where the bug appeared.
- **What is still unknown** — whether a guide attends an empty tour.
- **Who decides** — a named reviewer can ask for edits, close the draft or merge after checks. A release is a separate decision.

### Quiet checks for decisions a test might miss

A customer has exactly $50 in the cart. Should they get free shipping? A change from `>` to `>=` can answer that question without anyone noticing. This is an idea for review.

1. When a rule changes, compare a few small examples with the old version. Try $49.99, $50.00 and $50.01. Look for an existing test or an approved rule first.
2. If the choice is still unclear, leave one note for review. Show the input and both results. A model could explain the choice in plain words, using only the selected rule and the examples.
3. Keep everyday suggestions in a report. Wait for a person before changing what someone pays, what data they may see, or what gets deployed. When the owner decides, save a test so the same question stays answered.

Start with code and invented inputs. Keep production traffic, customer records and automatic changes out of this experiment. Measure useful findings and repeated false alarms. The [playbill task](benchmarks/open-model/project-tasks/fixtures/small.json) has a similar decision at exactly 90 minutes.

## Notes from Restless

I read the [Restless overview](https://www.restless.ai/) and the linked public product pages on December 19, 2026. The middle column summarizes what Restless describes for APIs. The last column suggests how Blasto could use the idea. These are design references. We have no integration with Restless and have not tested its service.

| Source | Idea from the API product | Blasto design |
| --- | --- | --- |
| [Agent recovery](https://www.restless.ai/agent-recovery) | Give the caller a recovery step and relevant docs inside an error. | A missing semicolon should produce a location, one specific hint and an example. Put the same fields in machine-readable diagnostics. Offer no guess if the cause is uncertain. |
| [Live debug](https://www.restless.ai/live-debug) | Let authorized users trace the request that failed. | Point to a private incident and the deployed revision. Store a small category and handler. Leave the original request with its operator. A public error should never reveal internal traces. |
| [Solicit feedback](https://www.restless.ai/solicit-feedback) | An agent can flag a confusing or missing feature as it works. | Let the developer preview a local note such as “The guide never said that staff count.” Group matching notes. External submission requires an explicit decision. |
| [Self-updating docs](https://www.restless.ai/self-updating-docs) | A resolved question can become a proposed documentation edit. People choose whether it becomes public. | Once the owner confirms a rule, suggest a small change to a function example and test. Show the diff. Regenerate the reference and agent files from the approved source. Keep private answers local. |
| [Documentation](https://www.restless.ai/documentation) | Use endpoint definitions and current context to keep reference material accurate. | Generate route descriptions and OpenAPI from the same types that check real requests. Compare the generated contract with the running example. |
| [Agentic docs](https://www.restless.ai/agentic-docs) | Give agents a concise way to retrieve relevant information. | Keep a short index, a chapter for each task and an offline reference. Include required versions and an example with exact output. Let people inspect the same material. |
| [MCP server](https://www.restless.ai/mcp-server) | Bring related tools into a coding agent. | Begin with a local, read-only assistant interface for documentation, signatures, related tests and diagnostic explanations. A tool for running code, contacting a model or opening a PR needs separate authority. |
| [Getting started](https://www.restless.ai/getting-started) | Walk a developer to a first successful call. | A first-run check should explain the toolchain, run one trusted example and replay a saved fix offline. Offer sign-in later. A first success should cost no tokens. |

### The improvement cycle

1. **Notice.** Group repeated reports that point to the same deployed function. A failed build, support question or unexpected total can also start a review.
2. **Understand.** Ask whether the problem is bad code, a confusing message, missing documentation, an environment issue or an unclear rule. For an unclear rule, ask a person.
3. **Reproduce.** Use the smallest invented input that shows the issue. Confirm behavior on the exact revision. If a repeatable case is missing, keep a report and stop automated repair.
4. **Improve.** Propose the smallest helpful change. A clearer example may solve the problem. A behavior change needs a regression test and an independent expected answer.
5. **Verify.** Check both targets, related routes and any browser example. Run the full suite. Look for changes outside the approved area.
6. **Review and remember.** Put the evidence in a draft. After approval, retain the test or documentation in Git. Measure whether this class of error happens less often. A closed or rejected suggestion should not keep coming back.

## Where errors come from

**Start small.** An empty order crashes the cart. The handler name and deployed version tell us where to look. A programmer writes a test with an invented empty order. No customer's actual order is needed.

| Source | Path in this checkout | Next useful check |
| --- | --- | --- |
| Blasto compiler and tests | [CLI diagnostics](docs/language/cli.md), a failing test or a checked arithmetic crash. | Give known errors a precise hint. Keep type errors and broken builds separate from deployed incidents. |
| Blasto server | [Server watch](docs/language/web.md#spot-a-server-problem) can report a panic, three consecutive HTTP 500 replies or a slow calculation. | Verify the event belongs to the current deployment. A slow response needs a timing test. |
| Browser, Selenium or headless Chrome | The [browser example](examples/browser-repair/) accepts a narrowly defined numeric failure and checks the result again. | Convert only known test output. Drop page content, cookies, screenshots and arbitrary commands. A general Selenium importer is still an idea. |
| OpenTelemetry | Filtered OTLP/HTTP JSON logs go to `/v1/logs`. | Check the collector strips unrelated fields. Ordinary logs and arbitrary traces do not qualify. |
| New Relic | [Custom webhook](examples/alerts/README.md#new-relic) to `/newrelic` for a chosen firing condition. | Check the account's notification template using synthetic data. Exclude recovery and reminder messages. |
| Datadog | [Custom webhook](examples/alerts/README.md#datadog) to `/datadog` with a fixed mapping and private header. | Check monitor retries, test events and duplicate notifications. |
| Cloudflare Workers | [Wrangler tail](examples/alerts/CLOUD.md#cloudflare-workers) can feed structured records to the sample filter. | Confirm the deployed Worker emits the chosen record. Treat ordinary Worker exceptions as a separate adapter project. |
| AWS | [CloudWatch Logs](examples/alerts/CLOUD.md#aws-cloudwatch-logs) through a small, scoped AWS CLI query. | Pin the log group, time range and deployed version. Try Lambda or ECS in a test account. |
| Azure | [Azure Monitor](examples/alerts/CLOUD.md) through a bounded query using Azure CLI. | Keep log reading independent of Windows signing credentials. |
| Google Cloud | [Cloud Logging](examples/alerts/CLOUD.md#google-cloud-logging) through a bounded gcloud query. | Select one resource and revision. Drop unrelated entries. |
| Other apps and support reports | A person can write a small test from an approved report. | Add explicit mappings for trusted application errors one at a time. Require review for any new field. |

**Important limit.** The [cloud input example](examples/alerts/CLOUD.md) reads already structured Blasto watch events. It cannot infer a correct test from a stack trace or search all of someone's cloud accounts. The [receiver](examples/alerts/README.md) accepts a narrow format. The provider examples were checked with synthetic inputs. Live end-to-end provider validation remains open.

### Keep the receiver outside the app

```text
App or monitor → filtered alert → private receiver → short incident
                                                           ↓
Owner's trusted checkout + approved test → optional repair job
                                                           ↓
                           checked suggestion → draft PR → person
```

- The running app stays available if the receiver, model or GitHub is down. Never wait for inference during a customer request. Keep public serving, intake, repair and release credentials separate.
- Bind the current receiver to loopback. For remote senders use an authenticated HTTPS proxy, a secret header and a narrow route. Keep request bodies and credentials out of logs. A separate machine needs a protected queue handoff.
- Save the service, handler, deployed Git revision and event kind. Keep one incident per combination. Do not store raw request bodies, IPs, cookies, prompts, stack traces or account identifiers. Treat every alert as untrusted input.
- **Current bounds** include 64 KiB per request or input line, 64 records per telemetry batch and 32 HTTP connections. Authenticated requests share a burst of 30 with one more per second. A mapping can keep up to three distinct incident files. A separate cloud sample is capped at 1 MiB and 256 entries.
- **Additional controls to build** include total disk and spend limits across all deployments, expiry for retired queues, drop counts and an operator pause switch. Test a burst of repeated failures. A flood should produce a count, never a flood of model requests or PRs.

### Make setup easy without sharing keys

Today, use [GitHub CLI login and Blasto model settings](docs/language/connect.md), authenticated webhooks and your provider's installed CLI. A proposed setup assistant would let you choose one source, show the exact access needed, send an invented alert, preview what gets saved and confirm that disconnecting works. Prefer delegated read-only sign-in where supported. New Relic and Datadog have different credential and application registration requirements. Check them separately before offering one-click setup.

## Who can do what

| Component | Allowed by design | Stop condition |
| --- | --- | --- |
| Public pull request | Run ordinary checks on a disposable runner. | No model secrets, owner permissions, signing or publishing. |
| Receiver | Validate and deduplicate allowed events. | An unknown sender, service, handler, version or shape stops intake. |
| Local repair worker | [Preview a queued panic](examples/alerts/QUEUE.md). With explicit authorization and a budget, attempt one eligible repair. | Stop on a stale revision, no matching test, wrong owner, prior attempt, failed check or exhausted budget. |
| AI model | Suggest one calculation or test inputs using permitted context. | No credentials, hidden answers, arbitrary commands, direct write access or production logs. |
| GitHub integration | Open a draft for an eligible verified fix on a new branch. | No self-approval, merge or release. Authentication, authorization, payments and credentials require human approval. |
| Human reviewer | Check the test, result, diff and scope. Request changes, decline or merge when checks pass. | An unresolved review or failing check blocks merge. Release authorization remains separate. |

The owner-run GitHub action and the local CLI have different controls. In the action, requesting a repair can lead to a draft by default for a real failure. In the terminal, `--pr` asks before submission. `--auto-pr` is an explicit choice for one eligible arithmetic crash on a pinned repository. A hosted call can cost money before the GitHub prompt appears.

The current [local hotfix trial](docs/language/web.md#try-a-fix-on-your-computer) needs an operator and a separate opt-in. Keep live production changes outside the default workflow. A future production rollout would need an independently approved artifact, health checks, limited traffic and a tested rollback. Some failures should simply turn the feature off and notify the owner.

## What to build and measure

### A first useful demonstration

Use a fictional cart with zero, one and three items. An empty order triggers an arithmetic failure. Send the same alert twice. The receiver should save one incident. Previewing it should cost nothing. A trusted test with an invented empty order reproduces the crash. One approved model attempt proposes a fix and the verifier checks an extra case that was held back. A simulated draft shows exactly one changed calculation. The original server still has its original code.

Run this first with a saved answer and simulated services. Then test one real sender with a dedicated non-production account and synthetic data. Compare successful and rejected cases, including a wrong revision, a full queue, a missing test and a provider timeout.

### Recommended sequence

1. **Make small programs useful.** Use a shopping list to exercise loops, arrays, conditions and understandable compiler errors. Confirm the same behavior on native Linux and WASI. Check a model’s reading, writing and repair attempts separately.
2. **Make the result inspectable.** Show related tests, example failures, a small counterexample and a change report. Make each tool work from a terminal and return structured output for agents.
3. **Protect one real workflow.** Follow the cart demonstration above from a separate receiver to one draft. Repeat the same alert many times. Prove the operator can stop it.
4. **Capture useful answers.** Let an owner convert a resolved question into a regression test or documentation PR. Generate examples, Markdown, the agent index and API reference from the approved source. Check that stale examples fail CI.
5. **Grow the language carefully.** Ask a human and a coding agent to build the same checkout with a product interface and namespaced calls. Count the decisions and unfamiliar syntax each needs. Try a shipping trait when two providers need it.
6. **Broaden integration.** Check each provider with one narrow connection. Add local, read-only MCP tools only after the CLI behavior is stable. Keep changing settings and opening drafts separate from reading docs.

### Related goals to keep in view

| Area | Direction |
| --- | --- |
| Speed and portability | Continue using Rust to emit native programs and WebAssembly. Inspect assembly where useful. Benchmark on real hardware. Keep browser, Workers, server, desktop and phone support distinct. |
| Execution | Start with predictable single-threaded behavior. Add async I/O for waiting on services, then worker threads and parallel work for independent CPU tasks. Respect container and VM CPU and memory limits. |
| Web and networking | Generate API docs from routes. Check Worker compatibility before deployment. Explore one portable HTTP call with native platform clients or Fetch. State differences in redirects, timeouts and permissions. |
| Hosting | Test Linux amd64 and arm64 Docker images. Keep Apache or Nginx as reverse proxies. Use normal OS isolation and resource limits. Website visitors get prebuilt examples only. |
| Migration | Extend the small PHP importer using side-by-side tests. For Python, JavaScript, Java, C#, .NET and Rust, first consider a process, HTTP or typed library boundary. Flag unsupported behavior. Avoid promises of automatic conversion of entire apps. |
| Distribution | Check Cargo, npm, Homebrew, Docker Hub, signed GitHub downloads and WinGet separately. Follow the [release guide](packaging/release/README.md). Keep the homepage and [README](README.md) clear about what users can install. |

### How we know it helps

Record the number of distinct incidents, repeated alerts suppressed, reports reproduced, cases needing a human answer, drafts accepted, incorrect suggestions rejected and regressions caught later. Track time to reproduce, time to review, model requests and cost per verified repair. Measure the overhead of observation on a healthy app. Look for fewer repeat failures and shorter investigations. Count declined changes as useful evidence when they prevent harm.

### Decisions for the maintainer

| Question | Recommended starting point |
| --- | --- |
| How much can run automatically? | Collect only approved events. Preview by default. Allow one draft attempt only for a trusted, reproducible case. |
| What becomes permanent? | A small reviewed test, rule, example or error hint. Keep raw logs and unresolved guesses out of the public repository. |
| Where should knowledge live? | Put reusable rules in versioned project files. Keep deployment settings and credentials private. |
| Which language feature comes first? | Keep the TypeScript-style grammar and familiar APIs. Prioritize observed errors in real programs. Verify fixes with new examples that never enter training. |
| What should a first-time user see? | One clear example they can run. Make advanced provider and automation settings optional. |

For the current delivery record, see [REVIEW.md](REVIEW.md). For the complete engineering roadmap, see [PLAN.md](PLAN.md).
