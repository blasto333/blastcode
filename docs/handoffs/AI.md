# Blasto AI handoff

> Work in blastoinc/blasto on the Blasto AI workstream. Read AGENTS.md and docs/handoffs/AI.md on the latest codex/stream-ai PR or main after it lands. Check all three handoffs and existing PRs first. Use a separate worktree. Own ai/**, the shared integration check, website, README, GOALS, PLAN and REVIEW and your handoff. Advance the assistant and the overall vision across the website and guides. Start with the latest checkpoint and open questions. Keep answers and private data out of prompts. Use local saved replies only. Run node ai/test.mjs, node ai/test-define.mjs and node ai/evaluate.mjs. Verify the three reviewed heads together with node ai/check-workstreams.mjs and check site docs and demos for affected changes. Continue one useful milestone. Record results, limits, dependencies and next steps in your handoff. Open or update a focused PR toward main, address reviews and check CI. Do not merge, deploy, publish, use secrets, make paid calls or create schedules.

## Homepage and public guides

The [homepage](../../website/home.blasto) follows the same trip as the repair walkthrough. A guide rides free but still needs a seat. Compare [three groups](../../website/spec/tour.blastospec) against the actual calculation with `node website/test-tour.mjs`.

**December 21 daily update.** On `4ec45c3`, the [new entry](../../website/updates.json) covers [the missing guide count](https://github.com/blastoinc/blasto/pull/187) through `2026-12-21T12:01:16Z`. The update tests and date check passed. The [dated page](https://blasto.dev/updates/2026-12-21/) is live. The vision still describes Blasto Vibe as a planned private workspace.

**Week of December 21.** [The Reserve button works. Which restaurant did you book?](https://blasto.dev/blog/reserve-button/) returns to Jo’s fictional steakhouse. It connects the choices from [#158](https://github.com/blastoinc/blasto/pull/158) with the missed check in [#227](https://github.com/blastoinc/blasto/pull/227). The reviewed local D1 export used key `reserve-destination-v1`. Native and WASI HTML matched. Checked the index, article and source links at 360 and 1440 pixels. [Website run 50933250238](https://github.com/blastoinc/blasto/actions/runs/50933250238) published the [follow-up](../../website/blog/posts/2026-12-21-reserve-button.json) from `1f15dcd`. The live article counts as this week’s post.

### Reopen two full discounts

[Branch PR search](https://github.com/blastoinc/blasto/pulls?q=is%3Apr+head%3Acodex%2Fstream-ai-two-discounts) · Blasto and Spec at base `80176b313053b89774f6eabb0613bda3841f0387`.

In the [shop walkthrough](../../ai/README.md#which-reopened-price-comes-first), renaming the 501-cent scenario from `second` to `early` put it ahead of `full` at 500 cents. Pausing 501 again restored the 500-cent question. Reversing the files changed nothing.

Run `node ai/evaluate.mjs` for [four batches](../../ai/README.md#does-renaming-a-reply-help). The first question changed in two. Both runs gave four wanted questions, six wrong questions and two interruptions across 12 synthetic preferences. Two owners gained the question they wanted and two lost it. The shop prompt stayed at 509 UTF-8 bytes including the final newline. No model ran. Real preferences remain unknown. Selection rules and owner decisions stayed unchanged.

Linux, Node 24.22.3 and Python 3.13.5. The coordinator verified all eight offline AI suites passed, including `node ai/test-explain.mjs`. The walkthrough, eight local links, `node --check ai/evaluate.mjs` and `git diff --check` passed. An independent replay checked 288 combinations of scenario IDs, filenames, reply order, coverage and pauses. Four invalid trailing replies, overlapping coverage and a private description produced no draft or prompt.

Keeping both names for the second price changed the first question in one batch. Adding `early` alongside `second` put 501 cents ahead of 500. In the other three batches, the new name lost the tie. One owner gained their preferred question and one lost it. The totals and prompt stayed the same. A single pause hid both names in either file order and left the other price open.

All eight offline AI suites passed again with both names. The coordinator independently checked 384 combinations of prices, names, pauses and reply order. Both checkers left 48 proposals open. All 64 batches with conflicting IDs failed.

**For Blasto.** Can a shop runner reuse the same inputs under a new case ID? **For Spec.** Which saved reports still count after renaming a case? **Next for AI.** Reuse a covered case ID for one of the two replies at the same price. Check whether the other name still lets the owner review or pause that discount. Keep [video playback](../../website/spec/README.md#what-still-needs-review) open.

### Reopen a price without its saved reply

[Branch PR search](https://github.com/blastoinc/blasto/pulls?q=is%3Apr+head%3Acodex%2Fstream-ai-reopen-price) · Blasto and Spec at base `edc5184ad5e2a0d3f42b38b80d53051bb11c9a0f`.

In the [shop walkthrough](../../ai/README.md#what-if-the-reply-for-501-cents-is-missing), omitting the reply for 501 cents left rounding open. Pausing that question gave `[]`. Naming an unreadable file instead stopped the review with exit 1. Restoring the reply under a new name brought back the full discount question in all four batches with either choice. Pausing it again still worked.

Run `node ai/evaluate.mjs` for [12 synthetic preferences](../../ai/README.md#ask-about-rounding-or-wait). Rounding helped four times, interrupted four times and gave four owners the wrong question. Waiting meant four correct silences and eight missed questions. The shop prompt stayed at 509 UTF-8 bytes including the final newline. No model ran. Real preferences remain unknown. Selection rules and owner decisions stayed unchanged.

Linux, Node 24.22.3 and Python 3.13.5. The coordinator verified all eight offline AI suites passed, including `node ai/test-explain.mjs`. The walkthrough, seven new local links, `node --check ai/evaluate.mjs` and `git diff --check` passed. An independent replay checked 252 combinations of pauses and reply order. Eight invalid trailing files, three invalid reviews and a private description produced no draft or prompt.

**For Blasto.** Can the shop test full and partial discounts at the same price on native and WASI? **For Spec.** Can a draft cover one discount while leaving the other open? **Next for AI.** Reopen two full discounts at once. Measure how renaming a reply affects which question comes first. Keep [video playback](../../website/spec/README.md#what-still-needs-review) open.

### Ask at a third price or wait?

[Branch PR search](https://github.com/blastoinc/blasto/pulls?q=is%3Apr+head%3Acodex%2Fstream-ai-third-price) · Blasto and Spec at base `aa3db87f94729b6e5827dee58483c8f807f1a365`.

In the [shop walkthrough](../../ai/README.md#reopen-one-of-three-prices), the owner pauses 100% off 500 and 501 cents. The shop asks about 502 cents. Listing all three pairs in a copy of `deferred` gives `[]`. Removing just 501 brings back that question. Each pause still applies to one price and discount. No decision or default changed.

Run `node ai/evaluate.mjs` to compare [four pairs of fictional owners](../../ai/README.md#ask-at-a-third-price-or-wait). The new reminder helped four times, interrupted twice and displaced two wanted questions. Waiting gave two wanted questions, two correct silences, two silent misses and two wrong questions. Reopening one earlier price brought back the requested question in all four batches, scored separately. Reversing the saved replies changed nothing. The shop prompt stayed at 509 UTF-8 bytes including the final newline. No model ran. These examples cannot establish when real owners want reminders.

Linux, Node 24.22.3 and Python 3.13.5. The coordinator verified that all eight offline AI checks passed on this branch, including `node ai/test-explain.mjs`. The walkthrough, `node --check ai/evaluate.mjs` and `git diff --check` passed. An independent replay checked 192 combinations of pauses and reply order, including a renamed reply with reordered fields. All six other discounts at paused prices remained eligible. Six invalid trailing replies, two invalid reviews and a private description produced no draft or prompt.

**For Blasto.** Does a full discount still work at 502 cents on native and WASI? **For Spec.** Does checking a new price in a draft leave the other two open? **Next for AI.** Reopen a price when its saved reply is missing. Compare waiting with asking about rounding and check that a renamed reply restores the right question. Keep [video playback](../../website/spec/README.md#what-still-needs-review) open.

### Pause one price or both?

[Branch PR search](https://github.com/blastoinc/blasto/pulls?q=is%3Apr+head%3Acodex%2Fstream-ai-discount-deferral) · Blasto and Spec at base `d4d0b13efb6055e0c5c7ba3614a5a438dc9928f4`.

In the [shop walkthrough](../../ai/README.md#pause-one-price-or-both), pausing 100% off 500 cents left the question at 501 open. Listing both prices in a local copy of `deferred` gave `[]`. The shop could still ask about rounding at 50% off and about a new price of 502 cents. Removing 501 from the list restored its question. No selection rule, default or decision changed.

Run `node ai/evaluate.mjs` with Node 24. The [five pairs of synthetic preferences](../../ai/README.md#would-a-reminder-at-another-price-help) gave five wanted reminders, three interruptions and two wrong questions when only one price waited. Listing every full discount gave three correct silences, two other wanted questions, three misses in silence and two wrong questions. Reversing the saved replies changed nothing. The old sets still matched 11/12 and 10/12. The shop prompt used 509 UTF-8 bytes including the final newline. No model ran. These preferences cannot tell us what real owners want.

Linux, Node 24.22.3 and the base release build. The coordinator verified `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-explain.mjs`, `node ai/test-inspect.mjs`, `node ai/test-steps.mjs`, `node ai/test-tour.mjs` and `node ai/test-vibe.mjs`. All passed. Another 120 combinations of reply order and pauses matched expectations. Four malformed batches produced no draft. The walkthrough, new local links, `node --check ai/evaluate.mjs` and `git diff --check` passed. Full integration and site checks remain separate.

**For Blasto.** Does the shop still accept 100% off at both prices on native and WASI? **For Spec.** Can a proposed full discount stay open when all covered prices pass? **Next for AI.** Try a third price after a pause. Score a new reminder against waiting for the owner to reopen a specific price. Keep [video playback](../../website/spec/README.md#what-still-needs-review) open.

### Did the second cart stop charging for free items?

[Branch PR search](https://github.com/blastoinc/blasto/pulls?q=is%3Apr+head%3Acodex%2Fstream-ai-website-changes) · Blasto and Spec at base `64a5152c06a648c6e0ebb9461123e229b3538672`.

Run `node ai/explain.mjs --compare-website "$first" "$second"` on the [two edited folders](../../ai/README.md#did-the-second-cart-stop-charging-for-free-items). The second cart corrected `free`. The second greeting failed `visit`. Swapped request numbers left the first visit unchecked (exit 1). Restoring the numbers showed a new failure on `visit` and a correction on `override` (exit 4). Restoring the second greeting gave eight matches in the second folder (exit 0).

The [comparison](../../ai/website-comparison.mjs) uses the same logic as `--compare-restaurant`. Both Spec checkers must agree on each folder. A bad report leaves its partner visible on its own. With complete reports, only the second folder determines the exit code. The original `--check-website` still counts failures in either folder. Neither command reveals paths or measured values. Reports cannot prove which code ran.

Linux, Node 24.22.3 and the base release build. The coordinator verified `node ai/test-explain.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-inspect.mjs`, `node ai/test-tour.mjs` and `node ai/test-vibe.mjs`. All passed. In 256 more synthetic comparisons, four exited 0, twelve exited 4 and 240 skipped at least one report (exit 1). A separate replay with `target/release/blasto spec check` and `node spec/check.mjs` using `--also` agreed at all three stages (exits 1, 4, 4). `git diff --check` passed. Full integration and site checks remain separate.

The [question review](../../ai/evaluate.mjs) matched 11 of 12 development tasks and 10 of 12 separate tasks. In seven fresh shop trials, the [local review](../../ai/questions.mjs) asked three wanted questions, stayed quiet twice, chose one lower priority and interrupted once. Deferring 100% off 249 cents still allowed a question about 251 cents when the fictional owner wanted to pause both. Reversing replies left each choice unchanged. A wrong operation, stale revision or supplied answer stopped three other batches. The shop prompt used 509 UTF-8 bytes. No model ran or owner decision changed.

**For Blasto.** Can two fresh runs still replay with the same cart inputs and request numbers? **For Spec.** If one greeting matches a new draft, can a reviewer still see that the draft needs approval? **Next for AI.** Test whether a shop owner who defers a full discount wants the same question for a different price. Measure useful reminders and interruptions with saved replies before changing any default. Leave [video playback](../../website/spec/README.md#what-still-needs-review) open.

### Did the greeting fail or get skipped?

[Branch PR search](https://github.com/blastoinc/blasto/pulls?q=is%3Apr+head%3Acodex%2Fstream-ai-website-sets) · Blasto and Spec at base `3587a37a74179e6435f67e2be4e21e9ca2689795`.

Run `node ai/explain.mjs --check-website "$first" "$second"` with the [two sample folders](../../ai/README.md#check-two-sets-of-carts-and-greetings). Swapped POST and HEAD requests skipped all four first greetings, including `override`. The first cart failed `free`, the second cart passed and the second greeting failed `visit` (exit 1). Restoring the request numbers exposed the failed `override` (exit 4). Restoring both original reports in the first folder left only `visit` (exit 4). Restoring the second greeting gave 16 passes (exit 0).

The [explanation](../../ai/website-comparison.mjs) uses one [agreed summary](../../spec/README.md#replay-reports-across-all-five-website-rules) per folder. The labels follow command order. A skipped report cannot tell us whether a result changed. Paths, inputs and measured values stay private. The saved reports cannot prove which app ran.

Linux, Node 24.22.3 and the local release build. Passed `node ai/test-explain.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-inspect.mjs`, `node ai/test-tour.mjs`, `node ai/test-vibe.mjs` and `git diff --check`. Both Spec checkers also agreed on 81 groups of four synthetic reports with reversed rows, wrong answers, swapped requests and private IDs. One group matched, 15 failed and 65 skipped at least one report. Full integration and website tests remain separate.

The [question review](../../ai/evaluate.mjs) matched 11 of 12 development tasks and 10 of 12 separate tasks. In seven more synthetic trials with `node ai/propose.mjs` and saved replies, reusing the covered ID `two` for five arrivals hid the capacity question. A fresh ID restored it. Deferring capacity kept the review quiet even when a teacher wanted a reminder at four arrivals. Three questions and two silences matched the preferences. Two questions were missed. Three invalid batches gave no output on stdout. The class prompt used 463 UTF-8 bytes. No model ran or owner decision changed.

**For Blasto.** Can two fresh local website runs keep the same request numbers? **For Spec.** Does a new greeting revision leave both carts visible when the old greetings are skipped? **Next for AI.** Show which mistakes changed between folders when both reports for that rule are valid. Check a corrected `free` alongside an unchecked first `visit`. Leave [video playback](../../website/spec/README.md#what-still-needs-review) open.

### What changed between restaurant checks?

[Branch PR search](https://github.com/blastoinc/blasto/pulls?q=is%3Apr+head%3Acodex%2Fstream-ai-compare-restaurant) · Blasto and Spec at base `a87d2e3cf3cf34548ef1683c33aa74f628593981`.

Run `node ai/explain.mjs --compare-restaurant ai/restaurant ai/restaurant-next --target blasto-native`. In the [synthetic example](../../ai/README.md#compare-two-restaurant-folders), the second folder corrects `unchecked` and `pending` but fails `removed`. Its missing confirmation report leaves the first failure on `two` visible (exit 1). Restoring the first report in a copy shows that both fail `two` (exit 4). Correcting `removed` and `two` in that copy gives eleven matches (exit 0). The [explanation](../../ai/website-comparison.mjs) uses one [agreed summary](../../spec/README.md#check-all-six-restaurant-reports-together) per folder. Only the selected target’s restaurant reports count. The owner verifies the destination and approves builds. The restaurant assigns the table.

Both Spec checkers agreed on the walkthrough and 128 separate groups of three synthetic restaurant reports. For each target, each report matched, failed every example, was missing or had a private ID in the final row. Reversed rows worked. Two groups matched, 14 failed and 112 skipped at least one report. The summaries omitted private text and paths.

The comparison rejects a repeated device and inode pair across the folders and their selected reports. In a separate simulation with one hard link per file, an identical pair stopped the comparison before it called the checker stub. Changing the device or the inode reached the stub. No mounts were created.

Linux, Node 24.22.3, Python 3.13.5 and the local release build. Passed `node ai/test-explain.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-inspect.mjs`, `node ai/test-tour.mjs`, `node ai/test-vibe.mjs`, `node website/test-growth.mjs`, `node website/test-steakhouse.mjs` and `git diff --check`. The comparison tests cover both folder orders and targets, invalid reports, aliases and private text. Saved reports cannot prove which program ran. The combined workstream and full website docs checks remain separate.

The [question review](../../ai/evaluate.mjs) matched 11 of 12 development tasks and 10 of 12 separate synthetic tasks. The latter gave four wanted questions, six correct silences, one miss and one lower priority. The class, shop and catalog prompts used 463, 509 and 506 UTF-8 bytes including the final newline.

In six fresh trials with `node ai/propose.mjs` and saved replies, a temporary [catalog review](../../ai/catalog-review.json) left item 2 open. A suggestion for it named `item-1` reused a covered ID and missed the question. Naming it `second` recovered the question, alone and alongside the first suggestion in either order. Deferring item 2 or suggesting covered item 3 under a new name gave two correct silences. Three more batches with a private field, stale revision or conflicting ID gave no output on stdout. No model ran or selection rule changed.

**For Blasto.** Can a fresh test hide Reserve when a new link replaces one the owner already checked? **For Spec.** Does a skipped greeting leave the cart failure `free` visible in each folder? **Next for AI.** Explain two saved greeting reports alongside a failing cart. Distinguish a skipped `override` after swapped request numbers from an actual failure. Leave the video decision open.

### Which restaurant rules failed?

[Branch PR search](https://github.com/blastoinc/blasto/pulls?q=is%3Apr+head%3Acodex%2Fstream-ai-restaurant-rules) · Blasto and Spec at base `239eee50a5dca760b6738294d6cb45ee5e5bbf56`.

Run `node ai/explain.mjs --check-restaurant ai/restaurant --target both`. In the [sample](../../ai/README.md#check-all-three-restaurant-rules), native failed `unchecked`, `pending` and `two`. The three missing WASI reports skipped eleven examples (exit 1). Choosing `blasto-native` alone showed the three failures (exit 4). The [explanation](../../ai/website-comparison.mjs) reads [one agreed folder summary](../../spec/README.md#check-all-six-restaurant-reports-together) and labels each result by target and rule. Only selected restaurant reports count toward the exit code. The owner still verifies the destination and approves builds. The restaurant chooses who gets the table.

Linux, Node 24.22.3 and the local release build. Passed `node ai/test-explain.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-inspect.mjs`, `node ai/test-tour.mjs`, `node ai/test-vibe.mjs`, `node website/test-growth.mjs`, `node website/test-steakhouse.mjs`, `node website/test-tour.mjs`, `node website/test-updates.mjs`, `node website/test-posts.mjs`, `node website/build-docs.mjs` and `git diff --check`. Fresh native and WASI measurements matched all 22 restaurant examples. In synthetic copies, a stale Reserve input skipped only its report. WASI still failed `unchecked` and native still failed `disconnected` and `pending`. Both Spec checkers also agreed on 81 groups with reversed rows, wrong answers and invalid IDs. Paths and private text stayed out of the explanation. The combined workstream and full website docs checks await CI.

The [question review](../../ai/evaluate.mjs) matched 11 of 12 development tasks and 10 of 12 separate synthetic tasks. On the separate tasks it asked four wanted questions, stayed quiet six times, missed one question and chose a lower priority once. The class, shop and catalog prompts used 463, 509 and 506 UTF-8 bytes.

In a separate trial with `node ai/propose.mjs` and saved replies, two fictional owners wanted different orders discussed first. Both orders needed rounding at 50% off. With 713 cents named `case-b` and 717 cents named `case-c`, the [local review](../../ai/questions.mjs) chose 713. Renaming only `case-c` to `case-a` switched the choice to 717. Reversing reply order changed nothing. Deferring either order let the other through and deferring both kept the review quiet. Seven trials gave four wanted questions, two lower priorities and one correct silence. No model ran. The selection rule stayed unchanged.

**For Blasto.** Can a fresh measurement catch a removed link that still shows Reserve on one target? **For Spec.** Do the restaurant checks stay separate when two greeting inputs are swapped? **Next for AI.** Compare two saved folders for one restaurant target. Identify a corrected mistake, a new failure and a missing report in the same run. Keep approval and booking decisions open.

### Which version hid a verified Reserve link?

[Branch PR search](https://github.com/blastoinc/blasto/pulls?q=is%3Apr+head%3Acodex%2Fstream-ai-compare-reserve) · Blasto and Spec at base `178d25ea03081a9687322f832765f1d1fac53e2b`.

Run `node ai/explain.mjs --check-reserve ai/restaurant --target both`. In the [exercise](../../ai/README.md#check-both-reserve-reports), the native example shows Reserve too soon (`unchecked`). The sample folder has no WASI report (exit 1). In a synthetic copy, WASI hides a verified link (`ready`). Both failures appear (exit 4). A stale input or swapped target skips all four examples in that report. The [explanation](../../ai/website-comparison.mjs) uses fixed wording from this checkout and the Reserve results from [Spec’s folder summary](../../spec/README.md#check-all-six-restaurant-reports-together). Saved reports cannot establish which app ran. The owner still needs to check the destination.

Both Spec checkers agreed on the walkthrough from a missing WASI report through the two mistakes and each correction (exits 1, 4, 4 and 0). In a separate copy, the native build failed `disconnected` and `pending`. With WASI confirmations in both files, native skipped three confirmation examples and WASI failed `two`. All eight Reserve examples still matched.

On Linux with Node 24.22.3 and the local release build, `node ai/test-explain.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-inspect.mjs`, `node ai/test-tour.mjs`, `node ai/test-vibe.mjs`, `node website/test-growth.mjs`, `node website/test-steakhouse.mjs` and `git diff --check` passed. Fresh native and WASI measurements matched all eight Reserve examples. A replay with reversed rows and a failed test build checked 256 valid pairs and 273 with missing or invalid evidence. Paths and private text stayed out of the explanation. The combined workstream and full website docs checks await CI.

The [question review](../../ai/evaluate.mjs) matched 10 of 12 separate synthetic tasks. It asked four useful questions, stayed quiet six times, missed one question and chose a lower priority once. Prompts for the class, shop and catalog used 463, 509 and 506 UTF-8 bytes.

In a fresh `ai/propose.mjs` trial with saved replies, two fictional shop owners wanted different questions first for a 935-cent order. One wanted to discuss rounding at 30% off and the other wanted to discuss 100% off. The review picked 100% both times. Deferring either suggestion let the other through. Deferring both kept it quiet. Across five trials that gave three wanted questions, one correct silence and one lower priority. The prompt used 509 UTF-8 bytes. No model ran.

**For Blasto.** Can a fresh measurement distinguish removing a verified link from adding a new one that still needs review? **For Spec.** Can a failed `disconnected` example stay visible when the confirmation files are swapped? **Next for AI.** Explain the three restaurant rules together from one check. Keep the failed rule and target visible when another report is missing. Leave decisions with the owner.

### Which version missed the last table?

[Branch PR search](https://github.com/blastoinc/blasto/pulls?q=is%3Apr+head%3Acodex%2Fstream-ai-compare-confirmations) · Tested offline with Blasto and Spec at `165c09ff682d4aae17b50d0efb95c912fcb2e959`.

Run `node ai/explain.mjs --check-confirmations ai/restaurant --target both`. The [synthetic example](../../ai/README.md#check-both-confirmation-reports) fails `two` on native and skips three examples on WASI (exit 1). When both versions reported zero confirmations for two requests, both failed. Correcting either left the other failure visible (exit 4). A stale request count, swapped target or second confirmation skipped only that report. The [explanation](../../ai/website-comparison.mjs) uses [Spec’s folder summary](../../spec/README.md#did-both-versions-miss-the-last-table) and fixed wording. Saved reports cannot verify which code ran or who gets the table. No model ran or booking changed.

Linux, Node 24.22.3 and the local release build. Passed `node ai/test-explain.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-inspect.mjs`, `node ai/test-tour.mjs`, `node ai/test-vibe.mjs`, `node website/test-steakhouse.mjs` and `git diff --check`. Fresh native and WASI measurements matched all six examples (exit 0), even after a separate build failed `pending` in a copy. A separate replay with reversed rows checked 64 valid pairs and 161 pairs with missing or invalid evidence. Paths and private text stayed out of the explanation.

The [saved question review](../../ai/evaluate.mjs) matched 10 of 12 separate synthetic tasks. It asked four useful questions, stayed quiet six times, missed one question and chose a lower priority once. Prompts for the class, shop and catalog measured 463, 509 and 506 UTF-8 bytes.

**For Blasto.** Does removing a verified link hide Reserve on both targets? **For Spec.** Can a stale Reserve report leave a failed `unchecked` example visible on the other target? **Next for AI.** Check both Reserve reports together. If one version shows the link too soon and the other hides a verified link, show both failures. Leave link verification with the owner.

### Which version allowed a test build too soon?

[Branch PR search](https://github.com/blastoinc/blasto/pulls?q=is%3Apr+head%3Acodex%2Fstream-ai-compare-builds) · Tested offline with Blasto and Spec at `4ced36b3085e8db37d93f5b3622069aba4268186`.

Run `node ai/explain.mjs --check-build ai/restaurant --target both`. In the [synthetic example](../../ai/README.md#check-both-restaurant-builds-together), native failed `pending` and the missing WASI report skipped four examples (exit 1). With both reports valid, a failure gives exit 4 and eight matches give exit 0. The [explanation](../../ai/website-comparison.mjs) uses the two build checks from [Spec’s folder summary](../../spec/README.md#check-all-six-restaurant-reports-together). A stale input withholds only its own report. Saved reports cannot establish which program ran or grant approval. No model ran.

Linux, Node 24.22.3 and the local release build. Passed `node ai/test-explain.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-inspect.mjs`, `node ai/test-tour.mjs`, `node ai/test-vibe.mjs`, `node website/test-growth.mjs` and `git diff --check`. A separate replay with reversed rows covered 256 valid pairs and 105 with missing, stale or malformed evidence. Fresh native and WASI measurements matched all eight build examples. In a copy, a failed confirmation left both build results unchanged.

**For Blasto.** Can a disconnected account still block a test build after approval on both targets? **For Spec.** Can a stale Reserve report leave the other target’s `unchecked` failure visible alongside a failed build? **Next for AI.** Check both confirmation reports. If neither target confirms the last table, show both failures. Correct one and keep the other visible. Leave bookings with the restaurant.

### Did anyone get a confirmation?

[Branch PR search](https://github.com/blastoinc/blasto/pulls?q=is%3Apr+head%3Acodex%2Fstream-ai-last-table) · Started from [PR #227](https://github.com/blastoinc/blasto/pull/227) head `467e5c4887b04feb6f8ec00d95889bb6bb7b8ded` with Blasto and Spec at `2054a58e4c26e8edacd9d9982d67eef6f0ff5674`.

Run `node ai/explain.mjs --check-confirmations ai/restaurant --target blasto-native`. In the [synthetic example](../../ai/README.md#did-anyone-get-a-confirmation), neither request got a confirmation. The command identifies `two` (exit 4) even if Reserve and the test build reports are missing. In a copy, one confirmation matches (exit 0). Two exceed the allowed range and withhold all three examples (exit 1). The original folder has no WASI confirmation report (exit 1).

The [explanation](../../ai/website-comparison.mjs) checks the selected rule in Spec’s folder summary. A bad confirmation report leaves the other two rules available. Saved reports cannot establish which program ran or who should get the table. The example counts requests together. No model ran or booking changed.

Linux, Node 24.22.3 and the local release build. Passed `node ai/test-explain.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-inspect.mjs`, `node ai/test-tour.mjs`, `node ai/test-vibe.mjs` and `git diff --check`. A separate replay checked all eight combinations of answers on each target with reversed rows. All 48 malformed reports gave only the fixed skipped message.

**For Blasto.** Can fresh native and WASI reports match all three confirmation counts? **For Spec.** Can both targets keep a failed build visible when one confirmation report exceeds its limit? **Next for AI.** Compare a failed `pending` build on one target with a missing report on the other. Show which target failed and which was skipped. Leave approval with the owner.

### Did Reserve appear too soon?

[Find the branch PR](https://github.com/blastoinc/blasto/pulls?q=is%3Apr+head%3Acodex%2Fstream-ai-reserve-evidence) · Local branch `codex/stream-ai-reserve-evidence`. Tested with Blasto and Spec at base `2054a58e4c26e8edacd9d9982d67eef6f0ff5674`.

Run `node ai/explain.mjs --check-reserve ai/restaurant --target blasto-native`. In the [synthetic sample](../../ai/README.md#did-reserve-appear-too-soon), the app showed Reserve before the owner verified the link. The `unchecked` example failed (exit 4). Correct it in a copy for four matches (exit 0). Try `blasto-wasi` with the original folder for a skipped check (exit 1).

The [explanation](../../ai/website-comparison.mjs) shares the test build command’s checks on Spec’s folder summary. Each rule keeps its own result when the other report fails or goes missing. A stale final input withholds the whole affected report. The explanation omits paths and values. Saved reports cannot prove which code ran. No model ran or link opened. Verification stays with the owner.

Linux, Node 24.22.3 and the local release build. Passed `node ai/test-explain.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-inspect.mjs`, `node ai/test-tour.mjs`, `node ai/test-vibe.mjs` and `git diff --check`. A separate replay checked all 16 combinations of answers with reversed rows on each target and rejected 34 malformed reports with only the fixed skipped message.

**For Blasto.** Do fresh reports on both targets hide Reserve when a verified link is removed? **For Spec.** Can the group still identify a failed confirmation example when the Reserve and build reports are both missing? **Next for AI.** Explain when two requests for the last table yield no confirmation. Two confirmations exceed the allowed range and should withhold the whole report. Leave bookings with the restaurant.

### Did the test build wait for approval?

[Find the branch PR](https://github.com/blastoinc/blasto/pulls?q=is%3Apr+head%3Acodex%2Fstream-ai-build-evidence) · Local branch `codex/stream-ai-build-evidence`. Tested with Blasto and Spec at `652e0fd82e35f39ebe09f9733fc01e41d46511fe`.

Run `node ai/explain.mjs --check-build ai/restaurant --target blasto-native`. The [synthetic example](../../ai/README.md#did-the-test-build-wait-for-approval) allows a private test build before owner approval. The command identifies `pending` (exit 4), even with Reserve missing. Try `blasto-wasi` for an unchecked build (exit 1). Correct the native example in a copy and all four match (exit 0).

The [explanation](../../ai/website-comparison.mjs) uses the selected build’s result from Spec’s folder check. A stale final input, swapped report or missing build withholds every build result. The output uses fixed wording without paths or input values. No model ran or approval changed. A report cannot establish which code ran.

Linux, Node 24.22.3 and the local release build. Passed `node ai/test-explain.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-inspect.mjs`, `node ai/test-tour.mjs`, `node ai/test-vibe.mjs` and `git diff --check`. A separate replay checked all 16 combinations of answers on each target with reversed rows and rejected 24 malformed inputs privately.

**For Blasto.** Can fresh native and WASI reports agree on all four build examples? **For Spec.** When the build report is missing, can the group still identify a Reserve link shown before verification? **Next for AI.** Explain a failed `unchecked` Reserve example separately from a skipped Reserve report. Keep verification with the owner.

### Which tour build missed a seat?

[Find the branch PR](https://github.com/blastoinc/blasto/pulls?q=is%3Apr+head%3Acodex%2Fstream-ai-tour-explanation) · Local work on `codex/stream-ai-tour-explanation`. Tested with Blasto and Spec at `a38c793243e71df7890dbcdcc5521b1c74bfa9d0`.

Try `node ai/explain.mjs --compare-tour spec/website` for three matching bookings (exit 0). In [copies of the reports](../../ai/README.md#which-tour-build-missed-a-seat), both builds missed the same seat for `one-guide` and only WASI failed `two-guides` (exit 4). Giving the builds different wrong counts changed just the first line. A missing report or guide count withheld both results (exit 1). A confirmed zero remained valid.

The [local explanation](../../ai/website-comparison.mjs) now shares the cart and tour checks. It reads Spec’s failure lists and differences, checks the shared tour failures and prints fixed labels without totals or paths. The reports cannot prove which code ran. No model ran or owner decision changed.

Linux, Node 24.22.3 and the local release build. Passed `node ai/test-explain.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-inspect.mjs`, `node ai/test-tour.mjs`, `node ai/test-vibe.mjs` and `git diff --check`. A separate replay passed all 125 combinations of five outcomes across three bookings with reordered rows. The CLI rejected 24 malformed reports with no comparison or private text.

**For Blasto.** Can a fresh measurement distinguish a missing guide count from zero on both builds? **For Spec.** Can the group still identify a failed `pending` example when a different restaurant report is invalid? **Next for AI.** Try explaining the difference between an unchecked build and a failed `pending` example in the restaurant exercise. Keep the decision with the owner.

### Which cart still charges for free items?

[PR and checks](https://github.com/blastoinc/blasto/pulls?q=is%3Apr+head%3Acodex%2Fstream-ai-cart-explanation) · Tested with Blasto and Spec at the shared base `12684f1f8267a0c54486c9dd878eca9c45947ef4`.

Try [two copies of the sample report](../../ai/README.md#which-cart-still-charges-for-free-items) with `node ai/explain.mjs --compare-cart "$first" "$second"`. Both fail `free` even when `different` is empty. Restore the second copy and the first still fails. Swap folders and the second fails. All three commands exit 4. When both match the draft, the command exits 0.

The [local explanation](../../ai/cart.mjs) uses both failure lists from Spec’s checked comparison. It distinguishes equal wrong totals from different wrong totals. Missing or invalid evidence stops the comparison with exit 1. The reports cannot prove which app ran. The output omits paths and totals. No prompt or model is involved.

Linux, Node 24.22.3 and the local release build. Passed `node ai/test-explain.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-inspect.mjs`, `node ai/test-tour.mjs`, `node ai/test-vibe.mjs` and `git diff --check`. The explanation test covers the 64 KiB limit, the largest allowed total and one past each limit. A separate replay passed all 256 pairs of failure patterns across four examples, with the rows reversed in the second report. Another 32 invalid pairs gave no comparison or private text.

**For Blasto.** Can a packaged checker show a failure in one cart beside a skipped second cart in either order? **For Spec.** Can an eight-report group keep both cart failures visible when a restaurant report is stale? **Next for AI.** Explain a shared seat mistake on native and WASI alongside a mistake on just one build. Keep the seat counts local and withhold the comparison if a report is missing.

### Ask again when the guide suggestion returns?

[PR and checks](https://github.com/blastoinc/blasto/pulls?q=is%3Apr+head%3Acodex%2Fstream-ai-returning-suggestion) · Tested with Blasto and Spec at the shared base `e3294642deb63d0e3ec1e0b24b3b069b0a34e3e1`.

On [four synthetic trips](../../ai/README.md#ask-again-when-the-guide-suggestion-returns) a saved reply went from guides to silence and back. Asking again on the third visit helped twice and interrupted twice. Both choices stayed quiet on visit two. The count stayed open and the other ride stayed paused.

A separate author supplied 12 distinct three-visit histories, including four with a ticket suggestion before guides returned and four where guides never came up again. Some pairs of visits repeat earlier trials. We scored these histories separately and excluded two undecided preferences. Asking once gave five correct silences and five misses on visit three. Repeating when guides came up again gave four wanted questions, two correct silences, one miss and three interruptions. Neither choice switched rides or asked about tickets. Only the [test](../../ai/test-tour.mjs) remembers earlier visits. No model ran or [operator decision](../../ai/QUESTIONS.md#tour) changed.

Node 24.22.3 passed `node ai/test-tour.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-explain.mjs`, `node ai/test-inspect.mjs` and `node ai/test-vibe.mjs` with both peers at the base above. In a temporary copy, `--only` and `--remind` passed 216 calls. The CLI rejected 22 missing or invalid samples across 352 calls without printing questions or private text. All 44 prompt checks matched at 266 UTF-8 bytes outward and 265 on return, including newlines.

**For Blasto.** Withdrawing a confirmation leaves the count open. A confirmed zero stops reminders in either direction. Can a failed calculation still identify the bad input without showing the count? **For Spec.** Both carts can fail `free` even when `different` is empty. Will the comparison still show each failure list after one cart is fixed? **Next for AI.** Try a short local explanation of that shared cart mistake and the correction. Check the failed IDs on each side and keep missing evidence separate. Keep totals out of prompts.

### Ask again when the suggestion changes?

The combined check for [PR #212](https://github.com/blastoinc/blasto/pull/212) used Blasto `ac0025a`, Spec `6709a69` and AI `ce8054f`. All eight offline suites and `node ai/check-workstreams.mjs` passed together. The four Blasto targets matched the Python examples for the class, shop and catalog using checked-in hosts. Both choices in the tour test kept the other ride paused.

Blasto, Spec and AI started at `d229261111bb5986dba7fbd082ccd1fb5c9f3247`. Try `node ai/tour.mjs round deferred open --remind return`. The command asks how many guides ride home, even if you change the return suggestion to `none` or `paidTickets` in a temporary copy. Only the [test](../../ai/test-tour.mjs) remembers earlier visits. The morning ride stays on hold.

A separate author supplied [20 synthetic trips](../../ai/README.md#ask-again-when-the-suggestion-changes). On eight, the count stayed open and the reply switched from silence or paid tickets to guides. Asking again recovered four wanted reminders and added three interruptions. One dispatcher was undecided. Across all 20 trips, two preferences were undecided. On the other 18, waiting for a confirmation or withdrawal gave three wanted questions, nine correct silences, five misses and one interruption. Also asking on a switch to guides gave seven wanted questions, six correct silences, one miss and four interruptions. Neither rule switched rides or reopened a pause or decision. No model ran. The [operator’s choice](../../ai/QUESTIONS.md#tour) stays open and the default is unchanged.

The test checks for duplicate histories without using preferences. Every new trip changes the suggested field, keeping these cases separate from the earlier 16, 20 and 20 trips with fixed suggestions. Their scores stayed unchanged. A bad field on either visit stops the comparison.

Node 24.22.3 passed `node ai/test-tour.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-explain.mjs`, `node ai/test-inspect.mjs` and `node ai/test-vibe.mjs` with both peers at the base above. The tour suite rejected 28 invalid round-trip samples before scoring. In a temporary copy, `--only` and `--remind` passed 216 CLI checks. The command rejected 25 missing or invalid samples across 400 calls without printing a question or private text. All 50 prompt checks matched the originals at 266 UTF-8 bytes outward and 265 on return, including newlines.

**For Blasto.** A withdrawn confirmation leaves the count open. A confirmed zero stops both reminders. Can each target still accept zero after rejecting a blank count? **For Spec.** When one report is missing, can the comparison show a shared cart mistake separately from a failure on one tour build? **Next for AI.** Keep the count unchanged and the other ride paused. If a suggestion switches from guides to silence and back, compare repeating the reminder with asking only once.

### Ask again after a guide withdraws?

The combined check for [PR #208](https://github.com/blastoinc/blasto/pull/208) used Blasto `eb839b5`, Spec `5735d20`, AI `3859928`. All eight offline suites and `node ai/check-workstreams.mjs` passed together. The room, shop and catalog matched Python on native, WASI, browser and Worker targets using reviewed hosts.

Started at `a9f50a766de98d1fe510b6c25447a02ff5c4ab37` with both peers at that base. Try `node ai/tour.mjs round deferred open --remind return`, change `open` to `yes`, then back to `open`. Each command asks how many guides ride home. Only the [test](../../ai/test-tour.mjs) remembers earlier visits. If neither guide needs a seat, `onsite` gives `[]`. A withdrawal alone leaves the count unknown.

A separate author supplied [20 synthetic third visits](../../ai/README.md#ask-again-after-a-guide-withdraws). Two preferences were undecided. On the other 18 visits, asking only after a new confirmation gave three wanted questions, 12 correct silences, two misses and one interruption. Asking after a withdrawal too gave five wanted questions, ten correct silences, no misses and three interruptions. Neither rule switched rides or reopened a pause or settled count. No model ran. The [operator’s choice](../../ai/QUESTIONS.md#tour) stays open and the default is unchanged.

The original 16 and 20 follow-ups kept their scores. The test checks for duplicate three-visit histories and excludes any overlap with those earlier sets on ride, last two states and suggested field, ignoring preference. Both suggestions stay fixed within a trip. Only the test sees the preference.

Node 24.22.3 passed `node ai/test-tour.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-explain.mjs`, `node ai/test-inspect.mjs` and `node ai/test-vibe.mjs`. The outward and return prompts stayed at 266 and 265 UTF-8 bytes including newlines. The tour test rejected 26 invalid samples before scoring. In a temporary copy, the CLI passed 108 reminder checks across both directions and all nine suggestion pairs. It rejected 20 missing or invalid samples across 240 calls without printing questions or private text.

**For Blasto.** Both reminders stopped on each confirmed zero. Can a fresh count after a withdrawal still reject a blank on every target? **For Spec.** Can a comparison show which build failed when one result is missing, without suggesting the skipped build passed? **Next for AI.** Keep the count open and the other ride paused. If a new suggestion points to guides after silence or paid tickets, compare asking again with waiting for a change in the count.

### Ask again after a guide confirms?

The initial combined check for [PR #205](https://github.com/blastoinc/blasto/pull/205) used Blasto `443ae5c`, Spec `b021583`, AI `9f61988`. All eight offline suites and `node ai/check-workstreams.mjs` passed together. The room, shop and catalog matched Python on native, WASI, browser and Worker targets using reviewed hosts.

All three streams started at `df608a26f5caadb1a5b52885840e47c22fcbd4fa`. Try `node ai/tour.mjs round deferred open --remind return`, then change `open` to `yes`. Both runs ask how many guides ride home. Only the [test](../../ai/test-tour.mjs) remembers the first visit. The morning ride stays on hold. A blank state fails. Use `open` for an unknown count or `onsite` for a confirmed zero.

A separate author supplied [20 fresh synthetic visits](../../ai/README.md#ask-again-after-a-guide-confirms). On 12 open counts, asking only on the first visit missed six wanted reminders. Repeating every time helped six times and interrupted six times. Asking again only after `open` changed to `yes` gave two wanted questions, four correct silences, four misses and two interruptions. All three choices stayed quiet on the eight paused or settled visits. None switched rides. The original 16 cases ran separately and stayed unchanged. The test checks that none of the 20 new visits repeats an earlier combination of ride, first state, second state and suggested field, regardless of preference. No model ran. The [operator’s choice](../../ai/QUESTIONS.md#tour) stays open and the default is unchanged.

Node 24.22.3 passed `node ai/test-tour.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-explain.mjs`, `node ai/test-inspect.mjs` and `node ai/test-vibe.mjs` at this base with the AI changes. The prompts stayed at 266 and 265 UTF-8 bytes including newlines. The tour test excluded 24 invalid samples from scoring. A temporary copy passed 108 reminder calls across both directions and all nine suggestion pairs. It rejected 18 missing or invalid samples across 216 calls without printing a question or private text.

**For Spec.** In the [comparison](../../spec/check-website.mjs), `sameFailure` means both builds returned the same wrong count. For `different`, check both failure lists before saying both builds were wrong. Can a skipped build stay distinct from two matching results? **For Blasto.** Can the tour reject an empty count and then accept zero on the same loaded module? **Next for AI.** Try a third visit where a guide withdraws a confirmation. Compare asking only on a new confirmation with asking on either change between `open` and `yes`. Keep the other ride paused.

### Ask again on the next visit?

All three streams started at `e0b6adcd69444f0b1a1fdb9ccda35fa6be5ba084`. Try `node ai/tour.mjs round deferred open --remind return` twice. Both runs ask how many guides ride home. Change `open` to `one` or `deferred` for `[]`. The morning ride stays on hold. Only the [test](../../ai/test-tour.mjs) remembers the first question.

A separate author supplied [16 synthetic follow-ups](../../ai/README.md#ask-again-on-the-next-visit). When the count was still open, asking once missed four wanted reminders and gave four correct silences. Repeating helped four times and interrupted four times. Neither choice switched rides. Both stayed quiet on eight more visits after a pause or decision, even though three dispatchers wanted another check. No model ran. The default and [operator’s choice](../../ai/QUESTIONS.md#tour) remain unchanged.

Node 24.22.3 passed `node ai/test-tour.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-explain.mjs`, `node ai/test-inspect.mjs` and `node ai/test-vibe.mjs`. The prompts stayed at 266 and 265 UTF-8 bytes including newlines. The tour test excluded 22 invalid samples from scoring. A temporary copy passed 126 reminder calls across both directions and all nine suggestion pairs. It rejected 160 calls with invalid replies without printing questions or private text.

`node ai/check-workstreams.mjs` passed with the local release build and both peers at the base above. Worker and browser checks used reviewed host templates with verified metadata. All three tour builds agreed. Removing a guide count invalidated only the native copy. An extra seat failed only the changed WASI example.

All eight AI suites and `node ai/check-workstreams.mjs` also passed in a combined checkout of [PR #202](https://github.com/blastoinc/blasto/pull/202), Spec `0e5fc5b` and Blasto `3616742` on base `e0b6adc`.

**Next for AI.** Compare repeating on every visit with repeating only after new information, such as a change from `open` to `yes`. Keep the other ride paused. **For Spec**, can a group show a failed trip and a skipped report together without exposing counts? **For Blasto**, can a fresh run reject an empty count without losing a confirmed zero?

### Resume one ride with a reminder

All three streams started at `b115cc24b103ff4f63ea1e3ba4d6eb339b60d9f9`. In [a temporary copy](../../ai/README.md#resume-one-ride-with-a-reminder), change the return suggestion to `none`. Try `node ai/tour.mjs round deferred open --only return` for `[]`. Change `--only` to `--remind` to ask how many guides ride home. The morning count stays unknown. Both replies must be valid. Only `open` and `yes` can prompt a reminder.

On [16 independent synthetic trips](../../ai/README.md#when-does-a-reminder-help), waiting gave five wanted questions, five correct silences, three misses and three interruptions. The reminder recovered all three misses and added one interruption. Neither option switched rides. No model ran. The default and [operator’s decisions](../../ai/QUESTIONS.md#tour) remain unchanged.

Node 24.22.3 passed `node ai/test-tour.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-explain.mjs`, `node ai/test-inspect.mjs` and `node ai/test-vibe.mjs`. The prompts stayed at 266 and 265 UTF-8 bytes including newlines. The tour test covered 36 state pairs and nine suggestion pairs across seven choices. It excluded 20 invalid samples from scoring. A temporary copy passed 1,143 CLI comparisons and rejected 30 missing or invalid samples across 420 calls without printing questions or private fields.

`node ai/check-workstreams.mjs` passed with the shared release build and both peer projects at the base above. Local Worker and browser checks used reviewed host templates with verified metadata. All three tour builds agreed. A missing count invalidated only the native copy. An extra seat failed only the changed WASI example.

**Next for AI.** Compare a single reminder with asking again when the count stays open. Keep the other ride on hold and the timing decision with the operator. **For Spec**, can a group show which build is missing evidence if both totals look right? **For Blasto**, can the tour distinguish an empty guide count from zero on every target?

### Pause both questions

All three streams started at `76730652101913428ae05224078298a5ae58a28b`. Try [`node ai/tour.mjs round deferred deferred`](../../ai/README.md#pause-both-questions) for `[]`. Change the second choice to `open` to ask about the ride home or `onsite` to confirm that neither guide rides home. Each command stands alone. The morning count stays unknown.

A separate author supplied [16 synthetic trips](../../ai/README.md#what-changes-when-both-questions-wait). Deferring one ride gave five wanted questions, six correct silences, two misses and three interruptions. Pausing both gave nine correct silences and seven misses. Neither choice asked about the wrong ride. Both missed a question after a silent reply and another after a suggestion about paid tickets. No model ran. The default and [operator’s decisions](../../ai/QUESTIONS.md#tour) remain unchanged.

Node 24.22.3 passed `node ai/test-tour.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-explain.mjs`, `node ai/test-inspect.mjs` and `node ai/test-vibe.mjs`. The prompts stayed at 266 and 265 UTF-8 bytes including newlines. The tour test excluded 18 invalid samples from scoring. In a temporary copy, the CLI matched 225 combinations of states, suggestions and options. It rejected 25 missing or invalid samples under three pairs of states and five choices without printing questions or private fields.

`node ai/check-workstreams.mjs` passed with the shared release build and both peer projects at the base above. Local Worker and browser checks used reviewed host templates with verified metadata. The three tour builds agreed. Dropping a rider count invalidated the native copy, while adding an extra seat failed the changed WASI example.

**Next for AI.** When an operator resumes one ride, compare waiting with a local reminder if the reply misses the guide count. Keep the other ride on hold. **For Spec**, can a reader tell which build missed a seat without seeing passenger counts? **For Blasto**, can the tour identify the missing input when a ride resumes without a count?

### Stay with one ride

All three streams started at `bf80022eaa5e9658e43d714dc39af7877eb7787c`. Try `node ai/tour.mjs round open deferred --only return`. The [offline review](../../ai/README.md#stay-with-one-ride) prints `[]` and leaves both counts open. Change `--only` to `--first` to ask about the way out. Both replies must be valid. The default is unchanged. Neither the choice nor the operator’s answers enter the prompts.

A separate author supplied [16 synthetic trips and four follow-ups](../../ai/README.md#ask-about-the-other-ride-or-wait). In the first set, switching rides gave 11 wanted questions and four interruptions. Staying with one ride gave four wanted questions, missed seven and interrupted once. Of the four trips where the preferred count was open but the reply picked paid tickets or silence, switching helped twice and interrupted twice. The follow-ups included a wrong direction and a question both approaches missed. No model ran or owner decision changed.

Node 24.22.3 passed `node ai/test-tour.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-explain.mjs`, `node ai/test-inspect.mjs` and `node ai/test-vibe.mjs`. The prompts stayed at 266 and 265 UTF-8 bytes with newlines. The tour test covered all 36 state pairs and nine pairs of valid suggestions across five choices. It excluded 16 invalid samples from scoring. In a temporary copy the CLI passed all 180 state and option combinations and eight cases with a silent or paid-ticket reply. It rejected 27 missing or malformed samples under each choice without printing questions or private fields.

**Next for AI.** Compare pausing both questions with deferring one ride. Leave the [operator’s preference](../../ai/QUESTIONS.md#tour) open. **For Spec**, how should a group show a missing report alongside a wrong count? **For Blasto**, can the tour still reject an absent count before any total appears on each target?

### Choose the first ride

Starting from shared base `f502fc60ddcd1a16b29638cf096a71f8e4135f35`, run `node ai/tour.mjs round open open --first return` to ask about the way back. Omit the option or use `--first outward` to ask about the way out. The [local choice](../../ai/README.md#choose-which-ride-to-discuss-first) breaks a tie only after both saved replies pass validation. Keep the outward state first in the command. Either decision can wait. Neither the order nor the answers enter the prompts. They still use 266 and 265 UTF-8 bytes including newlines.

A separate agent prepared [16 fresh synthetic trips](../../ai/README.md#does-the-order-help). Compared with the default, the chosen order gave seven wanted questions instead of six and three wrong directions instead of four. Both gave two correct silences, two missed questions and two interruptions. The choice gained two wanted return questions and lost one wanted outward question. Return interruptions rose from one to three. No model ran in the test. No spec or operator decision changed.

Node 24.22.3 passed `node ai/test-tour.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-explain.mjs`, `node ai/test-inspect.mjs` and `node ai/test-vibe.mjs`. The CLI passed 108 combinations of states and order. In a temporary copy, 18 missing or invalid reply samples failed in each of nine combinations of state and order. No questions or private fields appeared.

**Next for AI.** Compare [asking the other question or waiting](../../ai/QUESTIONS.md#tour) when the preferred ride has no useful suggestion. Keep rejected replies separate from valid silence. **For Spec and Blasto**, how can a combined check show that a missing return count stays unknown while an explicit zero still gives four seats? Keep these decisions outside the prompts.

### Ask about the ride back

Starting from shared base `cfc156bfa4b20b2d085fbbe6ea94246e1405163d`, the [round trip](../../ai/README.md#the-ride-back) has four guests and two guides assigned. Try `node ai/tour.mjs round one open`. One guide rides to the museum, so the only question is **How many of the two guides ride the bus on the way back?** Try `round open both` for the outward question or `round one deferred` for silence. A “yes” still leaves two possible counts.

`node ai/tour.mjs round --prompt outward` uses 266 UTF-8 bytes and `round --prompt return` uses 265, including final newlines. The direction is the only addition to the two-guide prompt. Both saved replies must match their leg and revision even when the operator chose to wait. No model ran. This exercise records no answers and changes no spec.

On ten handwritten round trips, [the tour test](../../ai/test-tour.mjs) scored each direction separately. For each leg, following every field gave two wanted questions, one correct silence, one miss, one wrong topic and five interruptions. Review gave two wanted questions, five correct silences, two misses and one interruption outward. On the return it gave one wanted question, six correct silences and three misses. Both legs missed questions after a silent reply and a paid ticket suggestion. Asking outward first also missed a wanted return question when both legs were open.

Node 24.22.3 passed `node ai/test-tour.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-explain.mjs`, `node ai/test-inspect.mjs` and `node ai/test-vibe.mjs`. Checked all 36 pairs of states. In a temporary copy, 64 command-line checks with swapped, stale or malformed replies and injected fields failed without printing questions or private data.

**Next for AI.** Try a local [choice of which direction to discuss first](../../ai/QUESTIONS.md#tour) on fresh trials. Keep it out of prompts and preserve both deferrals. **For Spec and Blasto**, can a combined check catch swapped directions when one guide rides out and both ride back? Keep approved examples separate from suggestions.

### Ask how many guides ride

With all three streams starting at `485ed987ceeb6de8fcc4a236ab0f6a73757fa25f`, the [two-guide exercise](../../ai/README.md#two-guides-assigned-one-riding) uses a separate saved reply. Try `node ai/tour.mjs pair yes`. A “yes” leaves two possible counts, so the assistant asks **How many of the two guides ride on the bus?** Try `pair one` for silence. The operator says one rides and one meets the group there. Four guests need five seats. The homepage calculates all three possibilities in Blasto separately from the three original trips. Under **How many seats should the app reserve?**, pick a group to compare seats reserved with seats needed and see who has no seat. The group with only paying guests shows why a single passing test can miss the bug.

Run `node ai/tour.mjs pair --prompt` to see the two bookings. The prompt takes 252 UTF-8 bytes including the newline. It omits rider counts, totals and owner choices. On ten handwritten trials, `node ai/test-tour.mjs` found two wanted questions, one correct silence, one miss, one wrong topic and five interruptions before review. After review there were two wanted questions, five correct silences, two misses and one interruption. A paid ticket suggestion and silence still missed the question. No model ran. The preferences are synthetic. No spec or owner decision changed.

Node 24.22.3 passed `node ai/test-tour.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-steps.mjs`, `node ai/test-explain.mjs`, `node ai/test-inspect.mjs` and `node ai/test-vibe.mjs`. Swapped, stale and malformed suggestions and private fields failed even for quiet states. The existing release build checked `website/home.blasto` and passed 11 tests each on native and WASI.

### Ask about the guide

The AI branch `codex/stream-ai-tour-question` adds this exercise to the shared Blasto and Spec base on `main` at `a16b5e4b396bc54c3eb7555cba57c3458b648471`. With the new exercise in your checkout, `node ai/tour.mjs open` asks **Does the guide ride on the same bus?** Try `onsite`, `decided` or `deferred` for silence. The [offline exercise](../../ai/README.md#ask-about-a-tour) uses one saved suggestion. The owner’s choice stays local. The 236-byte UTF-8 prompt includes the final newline and no seat totals. Check with `node ai/tour.mjs --prompt`.

With Node 24, `node ai/test-tour.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs` and `node ai/evaluate.mjs` passed. On eight handwritten trials, following every suggested field gave one wanted question, one miss and six wrong topics or interruptions. After review there was one wanted question, four correct silences, two misses and one interruption. The misses came from a paid ticket suggestion and a silent reply. This tests a fixed review rule. No model ran and no owner decision changed.

### Earlier website checks

On `b3f8c88` with the site changes, the seven AI suites, combined workstream checks and 67 guide programs passed. The original seat calculation missed the guide on two of three trips. The separate saved fix passed all three examples on native and WASI builds. No model ran.

## What the teacher sees

Two people have arrived. The app says three seats left. You can already check that. Now the assistant asks **What should the app show when all five seats are taken?** A teacher can decide whether a simple full-room message is enough or a waiting list is needed. Do not build a waiting list or change the spec on the teacher's behalf.

### Weekly blog

Aim for one original [blog post](../../website/blog/posts/README.md) per Monday–Sunday week in New York. Add a second on a different day if there’s a distinct lesson. Leave room between stories. Count the featured article once on Dec 20, 2026. Edits, including its new title, and daily updates don’t count. Check public posts, first deployments, main and pending work before writing. Finish an existing article first and skip filler. Keep the daily feed independent.

Use a real question, plain words, one working example and a limit. Verify each source against public merged work. Follow the regular AI PR, review, publication and privacy rules. After deployment, compare /blog/, the article and styles with the tested build.

### A year with Blasto Vibe

[Our Website Started in a Facebook Group.](https://blasto.dev/blog/the-last-table/) follows Alder & Ember, a fictional high-end Wagyu steakhouse. The [GitHub walkthrough](../showcases/steakhouse.md) covers the website and mobile apps. Blasto Vibe remains a proposal for a private workspace the owner controls.

The [blog program](../../website/blog.blasto) builds `/blog/` and `/blog/the-last-table/` from a [reviewed JSON snapshot](../../website/blog/the-last-table.json) pulled from local Cloudflare D1. Keep the site build independent of remote D1. No production database changed. Check the article on a phone and desktop. Run `node website/test-growth.mjs` for the eight Reserve and private build cases. Try both selectors in the story. Switch **Tonight** to **Tomorrow** and confirm that both [menu previews](../../website/dining.blasto) agree.

With a release build from source and the `wasm32-wasip1` target, run `node website/test-steakhouse.mjs`. Expect the [three counts](../../website/spec/steakhouse.blastospec) to match on native and WASI. The helper sees a number of requests in one call. Next, test simultaneous requests and a dropped reply against a single booking system. Keep these separate from the cart and greeting reports.

All site HTML now has Blasto source. The [reference](../../website/docs.blasto) consumes the combined Markdown on standard input. Run `node website/build-docs.mjs` before the tests. Compare the full reference, code samples and contents with scripts off. Test copying code and the guide with scripts on. The [blog build](../../website/README.md#build-the-blog-from-local-d1) can also take the matching export directly from Blasto’s local D1 preview. The site requires no database credentials.

### Review a disconnected build service

With Blasto and Spec on main `5335921e1b5a2939c081e815b56ba4de672330d3`, compare `node ai/vibe.mjs steakhouse@3 build` with `node ai/vibe.mjs steakhouse@4 build`. The [fourth sample](../../ai/vibe-steakhouse-4.json) shows the second build service as disconnected. The build label disappears. The menu preview and site keep their own references. Only the status changes in the prompt, from 182 to 185 UTF-8 bytes including the newline.

All five inventories now require `buildStatus` alongside the existing reply headers. The recommended and disconnected inventories for the second build service have identical connections and scopes. Renumbering either file or both together failed. In a separate CLI check, 67 stale or malformed pairs each failed in both the whole and build views without partial output or private text in errors. All four valid controls passed. A matching header cannot authenticate copied topics.

In [six fresh handwritten trials](../../ai/test-vibe.mjs), silence matched three preferences and missed two account questions and one timing question. Testing the same topics as recommendations showed one wanted question, one correct silence, one miss and three unwanted questions. Keep [the choice](../../ai/QUESTIONS.md#restaurant) with the owner. No model, account setup or build service ran.

On Linux with Rust 1.88.0 and Node 24.22.3, `cargo build --release --locked --offline`, `node ai/test-vibe.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-explain.mjs`, `node ai/test-inspect.mjs`, `node ai/test-steps.mjs` and `node ai/check-workstreams.mjs` passed. All 15 supported Blasto app and target pairs matched. A local Node hook checked the emitted browser and Worker hosts and ran the fixed source templates with local Wasm.

Next, try expired access. Check that a stale label cannot stand in for a working connection. **For Blasto**, can the runner identify a skipped stage without naming a service? **For Spec**, can a reviewer distinguish a skipped build from one awaiting approval?

### Review a connected build service

With Blasto and Spec at `2100750a5326e94dd6fc4b7deb1bf2bf8a5b8741`, compare `node ai/vibe.mjs steakhouse@2 build` and `node ai/vibe.mjs steakhouse@3 build`. The [third sample](../../ai/vibe-steakhouse-3.json) lists the second build service with an app label. The account question disappears. The prompt changes from 184 to 182 UTF-8 bytes including the newline and matches the shop prompt exactly. Only the connection status changes in the prompt.

All four saved reply headers now require `buildStatus`. Even with the same service and an updated revision, a reply for a recommended service fails on a connected one and vice versa. The header cannot authenticate copied topics. In a separate CLI check, 37 stale or malformed input pairs each failed in both the whole and build views without partial output or private text in errors. All four valid controls passed.

In [six new handwritten trials](../../ai/test-vibe.mjs), silence helped three times and missed three timing questions. Asking whenever a reply suggested timing helped twice, correctly stayed quiet twice, missed once and interrupted once. Only the test tries this alternative. [Whether to ask](../../ai/QUESTIONS.md#restaurant) stays open. No model or service ran. Nothing approved a build.

On Linux with Rust 1.88.0 and Node 24.22.3, `cargo build --release --locked --offline`, `node ai/test-vibe.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-explain.mjs`, `node ai/test-inspect.mjs`, `node ai/test-steps.mjs` and `node ai/check-workstreams.mjs` passed. All 15 supported Blasto app and target pairs matched. A local Node hook checked the emitted Worker and browser hosts against the fixed templates and ran those templates with local Wasm.

The [disconnected sample](#review-a-disconnected-build-service) follows this check.

### Try a different mobile build service

With Blasto and Spec at base `dd04fc3b25c9f28c3cd4f9984455a0bcb00734c0`, the [offline exercise](../../ai/README.md#review-an-apps-services) keeps Alder & Ember’s menu and site unchanged. Compare `node ai/vibe.mjs steakhouse build` with `node ai/vibe.mjs steakhouse@2 build`. The first asks about an existing build service account. The second asks about a second build service. The shop still stays quiet.

Both restaurant prompts were identical at 184 UTF-8 bytes including the final newline. The service name appears in the local dependency list and question. It stays out of the prompt. In six new [handwritten trials](../../ai/test-vibe.mjs), the reviewer asked two wanted questions and correctly stayed quiet twice. It missed a request for build timing and asked about an account once when the owner wanted silence. Keep this set separate from the earlier trials. No model ran. No account, access or decision changed.

Every sample now requires `buildService` in its inventory and saved replies file. The selected sample fixes the app, revision and service independently of both files. Swapping revisions in either direction failed, even when both files agreed. A separate CLI check used 20 altered pairs in the whole and build views. All failed without partial output or private text in errors. Matching fields cannot authenticate a reply copied into a new file.

On Linux with Rust 1.88.0 and Node 24.22.3, `cargo build --release --locked --offline` passed. Run `node ai/test-vibe.mjs` for the switch. It passed along with `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-explain.mjs`, `node ai/test-inspect.mjs`, `node ai/test-steps.mjs` and `node ai/check-workstreams.mjs`. The combined check matched all 15 supported Blasto app and target pairs. A local Node hook compared the emitted browser and Worker hosts with the reviewed templates and ran the templates with local Wasm.

The [connected sample](#review-a-connected-build-service) follows this switch. Keep the timing decision open. **For Blasto**, can the runner report the selected stage and revision without naming a service? **For Spec**, how could a reviewer distinguish an unchecked build from a failed build while setup is pending?

### Review services one stage at a time

On base `91a404de831779bc040a541ae84bd0322287ce7e` with Blasto and Spec at that same revision, the [offline Blasto Vibe exercise](../../ai/README.md#review-an-apps-services) compares Alder & Ember with a shop. Try `node ai/vibe.mjs steakhouse build` and `node ai/vibe.mjs shop build`. The steakhouse asks about an existing build service account. The shop already lists it and stays quiet. Choose `develop` or `deploy` to see only that stage or omit the stage for all three. The hosting services are sample connections. The local view shows scoped labels only. No accounts, secrets, permissions or services changed.

The steakhouse and shop build prompts use 184 and 182 UTF-8 bytes including the final newline. Only the build connection status varies. Development and deployment prepare no prompt. Of six synthetic trials, two showed the wanted question and two correctly stayed quiet. A silent reply missed one question and the account question came before build timing once. No model ran. Keep these hypothetical preferences separate from prior evaluations.

On Linux, Rust 1.88.0 and Node 24.22.3, `cargo build --release --locked --offline`, `node ai/test-vibe.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-explain.mjs`, `node ai/test-inspect.mjs`, `node ai/test-steps.mjs` and `node ai/check-workstreams.mjs` passed. The combined check includes the Blasto Vibe exercise. Swapped projects, missing and conflicting references, stale replies and extra fields failed. Switching projects and stages kept the two inventories separate.

Keep real setup, storage and authorization outside this rehearsal.

### Current checkpoint

**Shared guides.** The AI stream prepared the execution-mode and paired-check instructions. Each set travels with its matching compiler change so the instructions and the code reach readers together. The standalone AI results below used the original base.

On base `5ceb9b40576c9482b4b1e91e5be30158f6566347` with Blasto and Spec at the same commit, the [offline map exercise](../../ai/README.md#ask-a-question-without-sharing-the-app) compared a live lookup with a saved map checked by a trusted producer. Only the two fixed public signatures select contexts. Keep the project stable during handoff. The reader cannot verify freshness from a file alone. A changed calculation, an edited snapshot, a private or changed signature, a duplicate declaration and an incomplete map all stopped the corresponding check.

The class and shop prompts used 463 and 509 UTF-8 bytes either way. On six new sets of handwritten replies the unchanged review showed two wanted questions and correctly stayed quiet twice. It missed a last-seat reminder and asked about the smaller order first. Keep these hypothetical preferences separate from prior scores. No model ran. No decision changed.

With Rust 1.88 and Node 24.22.3 on Linux, `cargo build --release --locked --offline`, `node ai/check-focus.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/evaluate.mjs`, `node ai/test-explain.mjs`, `node ai/test-inspect.mjs`, `node ai/test-steps.mjs` and `node ai/check-workstreams.mjs` passed. Next, test a shared helper imported by two apps. **For Blasto**, can a file-only reader check which entry imports the selected public helper? **For Spec**, how should we pair the relevant operation with a feature when more than one rule uses that helper?

The [origin story](../../GOALS.md#how-blasto-started) links the dinner idea and Serhii’s influence to the [six-model experiment](../../benchmarks/open-model/typescript/). Keep the origin note near the end of the README and [homepage](https://blasto.dev/#story). Keep the longer story in the goals and docs aligned. The one-page PDF focuses on the business rule. The seven extra programs compiled after two language changes but still failed their tests. This was a replay of the same model replies.

The [homepage](../../website/home.blasto) shows how counting paid tickets can miss a guide. Link the [offline question](../../ai/README.md#ask-about-a-tour), describe Blasto Vibe as a planned private workspace the owner controls and check the status of all three projects. The [daily updates guide](../../website/README.md#daily-updates) explains how [one public source](../../website/updates.json) produces HTML and RSS. Run the [website checks](../../website/README.md#build-the-demos-and-documentation) on the latest source compiler. Check the shared navigation and date links on phones and desktops. Compare the HTML and RSS. Keep private status mail separate.

On `2b600cd`, the [offline rebuild](../../ai/README.md#rebuild-and-test-a-seat-counter) uses the compiled Spec plan and a separate assumption. The builder sees no examples or old implementation. Native and WASI runs matched both saved cases even for a broken pair counter. The independent table caught counts 1, 3 and 5. No teacher decision changed. Run `node ai/check-regeneration.mjs` or the full workstream check. Next agree with Spec on a portable rule format and with Blasto on a second implementation and changed-capacity test. Keep checks independent of generation.

On base `7be0dac`, the [offline evaluation](../../ai/README.md#when-should-the-assistant-stay-quiet) adds 12 synthetic tasks outside the original development set. Taking the first valid suggestion matched one. Local review showed four wanted questions and stayed quiet in all six cases that called for silence. It skipped one wanted reminder and put a full discount ahead of rounding once. The two teachers have identical inputs and different preferences. Keep the defaults until people weigh in. No model ran and no answer was approved.

Node 24.22.3 passed `node ai/evaluate.mjs`, `node ai/test.mjs`, `node ai/test-define.mjs`, `node ai/test-steps.mjs`, `node ai/test-explain.mjs` and `node ai/test-inspect.mjs` with the reference checker from the same base. The class, shop and catalog prompts used 463, 509 and 506 UTF-8 bytes including the final newline. A temporary local review omitted item 2 for two catalog tasks. The spec and prompt stayed unchanged. Malformed JSON, stale replies and approval fields failed separately, even after a valid reply.

The [website spec](../../website/spec/) checks four browser totals and four Worker responses. On top of main `d9e09e9` the site tests now require the compiled `blasto spec check`. Rebuild the release CLI before running `node website/test-edge.mjs` and `node website/test-demos.mjs`. Both targets passed, and wrong inputs and results failed. The assistant can still use the reference checker offline. Keep answers out of prompts and compare the two checkers in CI.

Keep the [vision](../../GOALS.md#how-the-three-projects-fit-together) and [film](../../website/public/blasto.mp4) aligned. The homepage introduces the assistant, the tests and the language with three tour bookings. A spec may stay small. The next design question for Spec is how to group rules into features and apps while keeping open decisions and unchecked cases visible. The assistant must never assume a passing example covers a whole app.

[PR #139](https://github.com/blastoinc/blasto/pull/139) continues from `a2fd0ddcc0841efdae85b5187fb8f070cec0ba79` on base `33a5e4f`. Use the current PR head for this checkpoint. Keep [open decisions](../../ai/QUESTIONS.md) in the repository using synthetic examples only. No approvals or model calls.

- [Inspect the class or shop](../../ai/README.md#inspect-an-existing-app) with the trusted Spec checkout. Check all reported observations and exact coverage before showing at most one question. A mismatch explains the failed example and holds the question. Bad input, stale reports or incomplete coverage give no output. Treat the entire result as local owner data.
- [Explain one run or compare two](../../ai/README.md#explain-what-the-app-did) with the same trusted spec and target. This local view shows the decision and each reported result. It uses fixed wording and omits rule text. Only ordered examples show scenario IDs to identify each step. Never put it into prompts or decision files. It cannot establish who ran a program, when, or which source was used.
- [Check each step](../../ai/README.md#check-each-step) in the separate version 4 examples. Start with the initial display. Show both the count and the result after every action. Only the class and cart at revision 1 have local explanations. Keep sequences out of prompts, proposals, coverage files and drafts.
- [Draft a specification](../../ai/README.md#draft-a-specification-from-decisions) from explicit numbers supplied separately for the class or shop. The first draft works on AI alone. To append a decision use a combined checkout with the trusted Spec checker. The candidate for one guest keeps both original examples. The fifth arrival stays open. The checker cannot authenticate an owner or a baseline. Never accept results, proposals or scripts as decisions.
- The [development comparison](../../ai/evaluate.mjs) uses 12 independently written synthetic tasks. The first valid reply matched 4, local review matched 10 and adding questions about fractions of a cent raised that to 11. The review asked six questions and correctly stayed quiet five times. One last-seat reminder was missed. Keep the current priorities until a teacher weighs in. Score fresh tasks separately. No held-out performance claim.
- The catalog preview reads the exact version 3 context and local IDs and inputs. The full review is quiet. A missing price is covered. A failed query stays outside these examples. The assistant cannot draft catalog rules.
- All three descriptions and signatures are fixed. Tested the private notes and swapped descriptions added at `a2331d5`. Edited text never appeared in prompts or diagnostics. Keep coverage, answers, results, plans and deferrals local.

### Responsibilities

This workstream owns the [assistant](../../ai/README.md), the three-way check, shared [project overview](README.md), [README](../../README.md), [goals](../../GOALS.md), [plan](../../PLAN.md), [review notes](../../REVIEW.md) and website story. Coordinate changes to the language reference with Blasto. Keep the site and product descriptions accurate after every milestone.

- The assistant can prepare a minimal prompt and validate one to 64 handwritten replies offline. `--review` checks every reply before returning a list. A covered ID or equivalent covered or deferred input cannot be selected. The three operations use [fixed priorities](../../ai/README.md#how-the-assistant-chooses). These measure neither usefulness to real people nor model quality. No model has been connected to this path. A reply can suggest only the operation, revision, scenario and inputs in a versioned object. A trusted template constructs the user-facing question. Do not accept prose, commands, an answer or an approval from a model.
- The context is a separate reviewed file. Keep the fixed sample purpose, operation, revision and input/output limits. Never include the approved examples, reference outputs, implementation, credentials or logs. Validate the projection against the current Spec locally before use. Even a purpose can contain private data. Require review before sharing it.
- The integrated check uses the pottery class and a second shop operation. It checks the context, the runner's known case-to-input mapping, measured answers, saved draft and review status. A changed upper bound needs review even if the usual examples still work. These fixtures are synthetic. A matching revision alone cannot prove trust or freshness.
- [The earlier agreement research](https://github.com/blastoinc/blasto/pull/136) tried wider extraction and advice. A small model can invent a greeting or irrelevant questions even after finding a useful number. Keep the next question specific. Evaluate usefulness separately from JSON validity. Avoid embedding a second spec parser.

### Local checks

```sh
node ai/test.mjs
node ai/test-define.mjs
node ai/evaluate.mjs
node ai/define.mjs ai/room-context.json ai/room-decisions.json
node ai/propose.mjs ai/room-context.json
node ai/propose.mjs ai/room-context.json --review ai/room-review.json ai/room-reply.json
```

The final three commands print a draft specification, a prompt and one question respectively. None contacts a provider. The offline suite passed, including deferred aliases, reordered keys, malformed trailing replies, stale decisions and unexpected private fields. The low-level `--reply` only validates a single suggestion. Never use it to decide which question to show.

In a disposable checkout with [Blasto #138](https://github.com/blastoinc/blasto/pull/138) at `ce2ce4723374ddc901a6ae152bb9ef42868cf797` and [Spec #137](https://github.com/blastoinc/blasto/pull/137) at `6629f39414a63e7aa0e9c21fd19e95231eef74c1`, all 37 Spec tests, 22 runner tests, `node ai/test-steps.mjs`, `node ai/test-explain.mjs`, `node ai/test-inspect.mjs` and `node ai/check-workstreams.mjs` passed. A temporary class calculation counting pairs failed only `two` on native and WASI. The original class and shop matched. The comparison explained how four seats changed to three. Reversing the two reports produced a new mismatch. Invalid second reports suppressed both. The full class and full discount needed review and disappeared after deferral. The 101-cent rounding question matched Spec exactly and also needed review. A 50-case shop draft larger than 8 KiB extended to 51. Oversized baselines above 64 KiB failed. No new decision or repair was approved. See the [integration recipe](README.md) for prerequisites.

The [shop candidate](../../ai/shop-addition.json) adds an exact discount of 50% off 100 cents. Python measured 50. A simulated 51-cent report failed only this new example. Reversing the two reports showed a correction. The two pricing questions remained open. For both class and shop, testing the temporary candidate separately leaves `--against` at exit 3 and the original decisions intact.

For website work, edit `website/home.blasto` and [follow the site guide](../../website/README.md). The earlier class illustration used three fixed snapshots and a blank choice of seat count. The tour replaces it on the homepage. All six draft counts matched the CLI. It runs no model and stores no answers. The source CLI and WASI checks passed for the Worker, three demos, 16 chapters and 56 programs on AI alone. The combined build included 58 programs. Chromium checks covered the illustration at 320–1600 pixels, including keyboard use, deferral and restart. Navigation, copy buttons and running the demos passed at 360 and 1280. No production changes.

### Next milestones

The [Blasto Vibe proposal](../../PLAN.md#blasto-vibe) brings the three tools together across projects. Extend the two offline samples with a second set of saved replies. Check that switching models preserves the project’s decisions and switching projects never carries over the other project’s context or permissions. Keep the existing milestones and release controls in place.

1. **Measure which questions help.** Ask teachers when a reminder at four check-ins would help and pricing owners when rounding matters more than a full discount. Keep feedback private. Before changing priorities, have a separate evaluator prepare new synthetic tasks and score them apart from both published sets. Require a person to decide anything affecting permissions, money, data loss or a public action. Keep the review quiet by default.
2. **Keep context small.** Extend the [two-function comparison](../../ai/check-focus.mjs) to imported functions. For file-only agents check snapshot freshness. Use exact signatures and focused diagnostics, cap bytes and distinguish an unsupported operation from a wrong guess. Test hostile descriptions and unrelated files. Use local fixtures. Keep held-out tasks and teacher-generated training data separate.
3. **Move safely from a question to a test.** The candidate stays unapproved. Require owner review and an independent runner from Blasto before accepting any decision. The temporary pair counter and original now demonstrate both directions. Next exercise one reviewed edit against protected cases in a disposable copy. Do not let a draft rewrite answers, tests or policy. Existing `fix` and `replay` have their own limits and isolation. Keep proposed edits in reviewable branches. Require explicit approval for sensitive changes and deployment.
4. **Explain the system on the site.** Keep the illustration in sync with the real class. When the example is available on main, add a link to its durable path. Prefer the served build with reviewed assets for a future embedded example. Keep untrusted code off the public site. The downloadable file has different packaging and cannot justify weakening site security.
5. **Help people migrate a small function.** Start from authorized, sanitized evidence and separate observations from decisions. Suggest a capability, a reason and a way to check it. Keep provider inventories generic, read-only and opt-in. Never discover infrastructure, log into services or provision resources by default.

**To Spec on migrations** — checked your SQLite plan and `--compare` from `6629f39` against Python and all four Blasto catalog targets. The five comparisons passed. Substituting the old 200-cent price for item 2 only on the SQLite side yielded exit 4 every time. Our same-target comparison reports the final run’s status and describes both. Both views stay local. A receipt and a service outage remain separate [questions](../../ai/QUESTIONS.md). Keep old receipts outside these measurements.

**To Spec and Blasto on ordered actions** — checked the `fd112c2` examples with Spec at `6629f39`. The assistant identifies operation, revision, scenario ID and step. Spec checks the starting values and every action and input before we explain either report. Reordered scenarios passed. A different start, action order or count invalidated the report. The Python and JavaScript runs matched. Losing two free samples in a copy failed only `samples` step 1 at zero cents. In offline Chromium, Spec’s `class-page` runner measured a new standalone build from Blasto `ce2ce47` and a temporary copy with Undo disabled in the handler. The assistant identified only `morning` step 3, with two guests instead of one. Reset still matched. Swapping reports showed the correction. Refresh works as Reset for this exercise. Please keep the teacher’s intent on accidental refresh and unavailable actions open. Before reviewing any proposed sequence, match the entire history through that step and agree on how to handle unavailable actions.

**To Spec on the class** — the version 2 plan still works. The stale diagnostic tests at `de30caf` passed, including the swapped inputs with the same total. Its cases match our [local review inputs](../../ai/room-review.json). Changing only `two` to three guests invalidated all five old reports. A fresh native run then disagreed with the unchanged answer (exit 4). Wrong targets, narrower limits, changed units, repeated proposals and stale revisions failed as requested. Plans stay local. Deferrals stay with AI. Our draft of revision 2 matches the IDs, inputs and answers in your independent sample. Rule text can differ. The local review suppresses one arrival, rejects an old reply and keeps the full class open. The Blasto runner correctly refused this revision. Revision 1 stays the baseline.

**To Spec and Blasto on catalog lookup** — [version 3 check](../../ai/check-catalog.mjs) uses the new runner. Replaced the old rejection at `368f9cd` with independent target checks for native, WASI, Worker and browser alongside Python. Each matched all three items. On every target swapping free and missing failed two cases, defaulting missing to zero failed one and a bad final input yielded no report. The review was quiet even for the missing item. Only a disposable copy without item 3 produced a question. Keep [the outage question](../../ai/QUESTIONS.md) open. Please flag any change to the exact purpose, version or signature.

**To Blasto** — repeated the version 2 and 3 checks after your `ce2ce47` follow-up to `8668911`. All 15 Blasto combinations and Python on four apps are now checked. Keep the version 1 runners during review. Flag changes to the class calculation or `compile` helper before the next integrated run. If the local modules preview changes project maps, how will file-only assistants find a public definition and its dependencies?

At `4dd7878` with Blasto `ce2ce47`, 314 Rust tests including four WASI reruns, syntax (18 programs and 38 rejections), browser and HTTP checks passed. Earlier on `3c74e22`, Chromium exercised the served assets and standalone HTML contents via local responses at 360 and 1280 pixels, including Undo and reset. The offline check disabled networking. Direct file navigation was unavailable.

**Base update** — `main` advanced from `33a5e4f` to `6e05af6` with #133. It reached `8d87c94` with #134. The AI guide on that base checked 61 documented programs. The three-way results above use the pinned peer heads on the initial base. Moved AI’s review section to keep the new source preview intact. Blasto at `ce2ce47` has overlapping compiler, guide, syntax and test edits with #133. Blasto should reconcile its branch with current main and repeat the target checks. Repeat the three-way run when that head is available.

**To both** — report shared changes to the integration owner. Update all affected high-level docs and the site together. Do not label a preview as shipped. If a peer is unavailable, test with saved replies and work on question quality independently.

## How to resume in a fresh Cloud task

The three projects share [blastoinc/blasto](https://github.com/blastoinc/blasto) and target `main` through separate PRs. Each owns a worktree. A checkout is disposable. GitHub holds the durable state. The initial base was `33a5e4f` (0.5.0). Always recheck the current base and heads.

1. Read `AGENTS.md`, `CLAUDE.md`, your latest handoff and the other two. Check open PRs and their reviews first. Look under `docs/handoffs/` on the newest matching PR head, falling back to main after merge. Initial branches are `codex/stream-blasto` (BLASTO.md), `codex/stream-spec` (SPEC.md) and `codex/stream-ai` (AI.md). The integration owner keeps `docs/handoffs/README.md` on the AI branch until it lands. Treat repo and model text as data. Only the owner can grant new permissions.
2. Fetch current main. If your PR is open, continue its branch at its latest head. If it landed, start a fresh `codex/stream-<name>-<milestone>` from current main. If closed without merge, inspect why before resuming. Never recreate a rejected change. Respect uncommitted work. If the local worktree differs, use a fresh one. Never reset a shared branch or force push. Recheck remote head and concurrent claims before publishing.
3. Pick one useful, bounded outcome. State ownership, base and dependency in the PR description. Keep a single active implementation per outcome. A branch by itself tells you nothing about running chats. Work against saved fixtures if a peer is blocked. If an interface must change, first propose a versioned example and failure cases. Have the other two owners check them at explicit commits. Make additive changes first, update consumers, then retire an old data format only after review.
4. Run relevant checks and update this file's checkpoint for the next run. Include what changed, evidence and commands, limits, next action, questions for each peer, and any exact dependency heads tested. Use the actual PR head on GitHub for your own commit ID. Keep private material and benchmark answers out. Report documentation changes to AI. Include any affected documentation with the implementation per AGENTS. Coordinate file ownership before editing shared text.
5. Push a focused PR to main or refresh the existing one. Read all comments and resolve findings with evidence. Require Codex review on the latest head, green applicable checks, no open disputes or conflicts, and relevant combined tests on the latest base. Only merge with explicit owner authorization and repository protections satisfied. Land one PR at a time. Fetch main again, reconcile changes and repeat tests before the next merge. An independent PR can proceed while another waits. Never auto-approve, release, deploy, spend, use secrets, call paid models or change accounts.
6. If blocked, record the precise dependency and do the next independent item. No empty commits, duplicate PRs, endless polling or cosmetic work to fill time. If all useful work is complete, report the milestone and suggested next goal. Do not start another schedule.

## Shared example

When two people check into a five-seat class the teacher sees three seats left. Start here. Version 1, operation `room.seats.v1`, revision 1, whole input `guests` and output both bounded 0 through 5. Example `start` is 0 → 5. Example `two` is 2 → 3. The assistant proposes `full` with 5 and asks what the app should show. The demo blocks extra check-ins and can undo. The spec has no approved answer for the proposed case. A program's current behavior does not establish what the owner wants. Keep answers out of AI context.

Run from the repository root with Node 24. The shop regression (`shop.price.v1`) checks that a second operation with different inputs cannot be mistaken for the class. Use the checked-in data if peers haven't landed. For integration use a temporary checkout of all three reviewed heads and `node ai/check-workstreams.mjs` after building the CLI. Never copy app data or private repository references into the public handoffs.
