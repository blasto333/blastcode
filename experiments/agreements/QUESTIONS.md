# Decisions for the experiment

The first pilot follows one calculation in an existing app. Match the behavior first, then the interface. Keep private examples with that app. Use the [setup interview](infra/) to record decisions. The public example uses a shop.

## What should the assistant ask next?

1. **Which cases must never change silently?** Save concrete examples, including zero and the first value past a limit. Show which saved answer an edit would change.
2. **What if a service changes?** Flag the official page for review. Keep the approved plan until a person verifies the difference.
3. **What can the assistant do alone?** Draft questions, suggest examples and run local checks. Require separate approval for private access, spending, changing permissions and deployment.

## Design choices

| Question | My recommendation | What would change my mind |
| --- | --- | --- |
| 1. How much should we convert at once? | One read-only function with an existing implementation to compare against. | Add a second function when we can explain the exceptions and reproduce them. |
| 2. If the code and screen disagree, which wins? | Keep the discrepancy as a failing test. Ask the owner which behavior to preserve. | A dated customer agreement can settle an entitlement. Never silently rewrite it to match the latest code. |
| 3. Should we copy the look or the behavior first? | Match behavior first with a simple form. Track the original design separately. | For a workflow that depends on layout, add screenshot checks for the critical controls. |
| 4. Should Blasto operate an existing app automatically? | Start with a person using a test account. Keep recordings local. | Consider an opt-in browser recorder once it can reliably exclude sensitive fields and prevent writes. |
| 5. Should agreements become part of Blasto? | Plan first-class checks in the language tools. Today the importer is separate. | Add core syntax only if reviewers consistently catch more mistakes or need less time than with ordinary tests. |
| 6. Who can expand an assistant’s powers? | Require an owner decision for new spending, permissions, refunds and access to private data. | A written delegation can name another reviewer and a specific limit. |
| 7. What if no option satisfies the promise? | Stop and ask the person responsible for that promise. Keep the reason. | A pre-approved fallback with explicit limits can be tested like any other rule. |
| 8. Can a new policy change an old ticket? | Keep terms at purchase. Preserve the original two-hour cutoff for every imported 0.1 ticket. | A documented, approved change with explicit customer protection needs its own migration tests. |
| 9. Where should pages run? | Prebuild shared pages. Use Worker WebAssembly for decisions that need current server data. | Benchmark cold starts, response time and cost before moving all HTML into the Worker. |
| 10. How do we judge success? | Use unseen cases, intentional bad edits, false alarms, time to review and corrections by the owner. | Expand beyond one workflow once the independent checks catch meaningful errors with less review work. |

## One decision worth testing

Give reviewers the same shipping edit with and without Rush. Compare reading the source, running the [small loop](tests/independent.mjs), checking a [Cedar policy](cedar/) and reading the [Blasto comparison](tests/compare.mjs). Ask each reviewer for the first price where permission changes, who must approve it, and what remains untested. Randomize the order and use fresh variants to reduce practice effects. The current run establishes the answer. Review time remains unmeasured.

[Allium](https://github.com/juxt/allium) is a useful comparison for state changes. [Daml](https://docs.canton.network/appdev/modules/m3-choices) models rights consumed once. [Cedar’s symbolic compiler](https://github.com/cedar-policy/cedar/tree/main/cedar-policy-symcc) may handle broader policy claims. Only the concrete Cedar evaluator was run here.
