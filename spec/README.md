# Blasto Spec

[language.blastospec](language.blastospec) is the BlastoSpec for the Blasto language itself. The other spec files in this folder, including the saved results and proposals, are example apps that show the BlastoSpec format. They are not part of the Blasto language.

Two people arrive for a five-seat pottery class. **Three seats are left.** If the app says four, the teacher could let in one person too many.

[The class spec](room.blastospec) records the teacher’s rule in two examples. Start with five seats. After two arrivals, show three. A separate program called a runner tries the examples in your app. Blasto Spec compares the reported inputs and results with the saved examples. It flags a wrong count and rejects a report for three arrivals when the example calls for two.

## Check a spec with Blasto

**Source preview after 0.5.0.** The native Blasto command includes the checker. You can use the spec language with an app written in any programming language. Keep the JSON files with your app. You do not need to install another package, start a service or sign in.

From the repository root, build once and check the [website cart](website/cart.blastospec).

```sh
cargo build --release --locked
target/release/blasto spec check spec/website/cart.blastospec
```

Expect `{"examples":4,"state":"valid"}`. The file makes sense. To check an app, you also need results measured by a runner you trust. Here is a saved report from the class example.

```sh
target/release/blasto spec check spec/room.blastospec --results spec/room-results-v2.json --target python
```

Expect `examples-match` for two cases. This checks the saved observations. It cannot tell who ran the app or whether it has changed since then.

With the new executable on your PATH, use `blasto spec --help`. `blasto spec check` reads local data and writes JSON. It never runs the app, calls an AI service, edits files or approves changes. Only [`blasto spec describe --ai`](#describe-an-app-in-plain-words) calls an AI. [`blasto spec ask`](#ask-a-question-about-the-specs) answers from the same files and stays offline. The checker needs neither Rust nor Node at runtime. The npm wrapper still uses Node to start the binary.

| What you want | Add to `blasto spec check FILE` |
| --- | --- |
| Check that the file is valid | No extra flags |
| Give a separate runner the inputs without answers | `--plan` |
| Check a saved report | `--results REPORT --target ID` |
| Compare two implementations | `--compare OLD_ID OLD_REPORT NEW_ID NEW_REPORT` |
| Review a new question about a single call | `--proposal DRAFT` |
| Protect an independently approved revision | `--against BASE`, alone or with a mode above |
| Check up to eight single-call specs | Repeat `--also FILE` with an optional `--results REPORT --target ID` after each file |

Exit 0 means valid or matched for the selected check. Exit 1 means invalid input, 2 means a partial check, 3 means review needed and 4 means a mismatch. For an older version 1 ID-only report, omit `--target` and expect a warning. Prefer a measured report. Use a trusted baseline from a separate file and review changes before adopting them. On Windows, close other readers of the baseline so the checker can rule out hard links.

## Describe an app in plain words

A new teacher joins the pottery studio and wants to know what the booking app does. They should not have to read JSON. **In the source build, `blasto spec describe` gives an offline overview by default.** No account or key is needed.

**Source preview after 0.5.0.** Build Blasto as above. From a project with a `spec` folder, run one command.

```sh
blasto spec describe
```

Expect four sections about the app and its users, key actions, sign-in and runtime rules, and open questions. The same files give the same offline overview. Compare the details with your specs before you share them. A description does not check or approve a rule. See [how the command works](../docs/language/spec-describe.md) for the file format and a full example description.

| What you want | Command |
| --- | --- |
| Read the `spec` folder here | `blasto spec describe` |
| Read another folder | `blasto spec describe my-specs` |
| Read only some files | `blasto spec describe spec/room.blastospec spec/cart.blastospec` |
| Write in Spanish | Add `--language es` or `--language Spanish` |
| Save to a new file | Add `--out description.txt` |
| Send the files to an AI | Add `--ai` |
| Choose the AI yourself | Add `--ai claude`, `--ai codex` or `--ai saved` |

A folder means every `.blastospec` file directly inside it. Files ending in `.json` still work. If a folder has both `room.blastospec` and `room.json`, only `room.blastospec` is read. Folders within it and links are skipped, so name them yourself if you need them. Both kinds of file contain JSON. They can use any fields, as long as they are valid JSON and no larger than 512 KiB together.

Your specs can be written in any language. Without `--language` the description is in English. `--lang` is a shorter name for the same option. Offline, Spanish uses formal usted. Other languages fall back to English. Excerpts stay in their original language.

### Which AI does it use?

Only `--ai` turns on AI. You never give this command a key. With no provider after `--ai`, Blasto uses the first of these that you have set up.

1. Your saved [`blasto connect ai`](../docs/language/connect.md#save-a-model-choice) choice. This needs Node.js 22+. A hosted choice reads its key from your environment.
2. Claude Code (`claude`), with the account you signed in with.
3. Codex (`codex`), with the account you signed in with.

**The spec files are sent to that AI.** Blasto prints its name and the file names first. A hosted AI may cost money or count toward your plan. Keep passwords and customer data out of specs. A small local model may miss parts of a long spec, so name fewer files.

The description goes to standard output. Progress and errors go to standard error. Exit 0 means the description was written. Exit 1 means it was not, and the message says what to fix. `--out` never replaces a file.

## Ask a question about the specs

The teacher asks how many seats are left before anyone arrives. They should not have to read JSON, and they may not want to call an AI. **`blasto spec ask` reads the specs on this computer and answers from the matching rules.**

**Source preview after 0.6.0.** Build Blasto as above. From the repository root:

```sh
target/release/blasto spec ask spec/room.blastospec How many seats are left before anyone signs up?
```

Expect an answer that cites `room.blastospec` and the start example, which says all five seats are available. The exact wording comes from the matching items. A how-many question also prints a count of the distinct items it found.

| What you want | Command |
| --- | --- |
| Ask about one file | `blasto spec ask spec/room.blastospec How many seats are left?` |
| Ask about a folder | `blasto spec ask spec How many seats are left?` |
| Pass the question as one value | Add `--question "How many seats are left?"` |
| Get JSON | Add `--json` |
| Write in Spanish | Add `--language es` or `--language Spanish` |

It finds files the same way as describe. The question can be the remaining words. `--lang` is a shorter name for `--language`. Spanish answers use formal usted. The command never calls a model and never needs a key. If nothing matches, it says the specs do not mention that. Exit 0 means an answer was written. Exit 1 means the question could not be read. Compare the answer with the specs before you share it.

## Check both website rules together

Three $5 items should cost $15. A greeting request that tries to set the server clock should return 400. The [website drafts](website/) include these two cases and six more.

Use the source build above. First check both files. Then try the same check with two synthetic sample reports.

```sh
target/release/blasto spec check spec/website/cart.blastospec --also spec/website/greeting.blastospec
target/release/blasto spec check spec/website/cart.blastospec --results spec/website/cart-results.json --target blasto-browser \
  --also spec/website/greeting.blastospec --results spec/website/greeting-results.json --target blasto-worker
```

Both files are valid. The first command lists eight **skipped** examples because there are no observations. The second passes all eight. For fresh measurements, run the website tests separately.

Try just the cart report. Four cart examples should pass and four greeting examples stay skipped. Expect exit 2.

```sh
target/release/blasto spec check spec/website/cart.blastospec --results spec/website/cart-results.json --target blasto-browser \
  --also spec/website/greeting.blastospec
```

In a copy of the cart report, change the total for `free` to 1. Supply that copy alongside the greeting report. Only `free` should fail. An invalid report leaves every example for that rule unchecked. The other check still runs.

Repeat `--also FILE` for each extra rule, up to eight trusted single-call specs in all (versions 1–3). Choose the paths and targets yourself. Each report needs its own `--target`. Use the single-file command for plans, baseline reviews, proposals, comparisons and ordered actions. Neither form runs the app.

The version 1 summary lists all `checks` in command order. Each shows `file` and `report` status and separate `passed`, `failed` and `skipped` IDs. A valid file adds its operation and revision. A report for a valid file adds the chosen target. If a file is invalid, its IDs are unknown. Run that check alone for details. Keep reports and summaries local.

| Exit | Overall state | Meaning |
| --- | --- | --- |
| 0 | `valid` or `examples-match` | All files are valid without reports, or every file has a matching report |
| 1 | `invalid` | Invalid input, even if another example failed |
| 4 | `mismatch` | At least one mismatch, even if some reports were omitted |
| 2 | `partial` | At least one report matched, some were omitted and none failed |

The [Node 24 helper](check-website.mjs) uses separate checks on the two fixed website drafts. Run `node spec/check-website.mjs --cart spec/website/cart-results.json --greeting spec/website/greeting-results.json`. Expect the same passed, failed and skipped IDs.

This is a local preview. It cannot verify who produced a report or whether the site is live. The video playback question stays open.

### What if POST and HEAD trade places?

Both requests should return 405. Swapping their request numbers invalidates the greeting report. The cart check can still catch a charge for a free item.

```sh
work=$(mktemp -d)
cp spec/website/cart-results.json spec/website/greeting-results.json "$work/"
```

Edit only the copies. In the cart, set `actual` for `free` to 1. In the greeting, set `actual` for `override` to 200 to simulate accepting a visitor’s choice of hour. Change `inputs.request` to 4 for `post` and 3 for `head`. Leave both 405s alone.

```sh
target/release/blasto spec check spec/website/cart.blastospec --results "$work/cart-results.json" --target blasto-browser \
  --also spec/website/greeting.blastospec --results "$work/greeting-results.json" --target blasto-worker
```

Only `free` fails. All four greetings are skipped (exit 1). Check the greeting alone to see that `post` used request 4.

```sh
target/release/blasto spec check spec/website/greeting.blastospec --results "$work/greeting-results.json" --target blasto-worker
```

Restore just the request numbers (`post` to 3 and `head` to 4) and check both reports together again. Now **`free` and `override` both fail** (exit 4). Restore `override` to 400 and only `free` fails (exit 4). Restore `free` to 0 and all eight pass (exit 0).

### Which greeting report failed?

Suppose one run let a visitor set the hour. A later run mixed up the POST and HEAD request numbers. You can still see the first mistake.

Use `--also` to check the same draft twice. Both reports use `blasto-worker` and `--compare` requires two different targets. Read the two entries in command order. The summary leaves out file paths.

```sh
work=$(mktemp -d)
cp spec/website/greeting-results.json "$work/first.json"
cp spec/website/greeting-results.json "$work/second.json"
```

In `first.json`, set `actual` for `override` to 200. In `second.json`, set `actual` for `visit` to 503 to simulate an unavailable service. In that second copy, also set `inputs.request` to 4 for `post` and 3 for `head`.

```sh
target/release/blasto spec check spec/website/greeting.blastospec --results "$work/first.json" --target blasto-worker \
  --also spec/website/greeting.blastospec --results "$work/second.json" --target blasto-worker
```

Run the command again after each change. The failed visit only appears once the second report has the right inputs.

| Step | First report | Second report | Exit |
| --- | --- | --- | --- |
| Check the edited copies | 3 pass, `override` fails | 4 skipped | 1 |
| Restore request 3 for `post` and 4 for `head` in the second copy | 3 pass, `override` fails | 3 pass, `visit` fails | 4 |
| Restore 200 for `visit` in the second copy | 3 pass, `override` fails | 4 pass | 4 |
| Restore 400 for `override` in the first copy | 4 pass | 4 pass | 0 |

### Check two website runs together

The second cart stopped charging for free items. The second greeting failed on a normal visit. To tell whether that failure is new, you need a valid first greeting too.

Make two copies of the sample reports. Each folder stands in for one run. For a real comparison, save each run in its own folder and check the reports unchanged.

```sh
first=$(mktemp -d) || exit 1
second=$(mktemp -d) || exit 1
cp spec/website/cart-results.json spec/website/greeting-results.json "$first/"
cp spec/website/cart-results.json spec/website/greeting-results.json "$second/"
```

Make three edits to the copies. Leave the second cart alone.

| File | Example | Change |
| --- | --- | --- |
| `$first/cart-results.json` | `free` | Set `actual` to 1 |
| `$first/greeting-results.json` | `head` | Set `inputs.request` to 3 |
| `$second/greeting-results.json` | `visit` | Set `actual` to 503 |

```sh
target/release/blasto spec check spec/website/cart.blastospec --results "$first/cart-results.json" --target blasto-browser \
  --also spec/website/greeting.blastospec --results "$first/greeting-results.json" --target blasto-worker \
  --also spec/website/cart.blastospec --results "$second/cart-results.json" --target blasto-browser \
  --also spec/website/greeting.blastospec --results "$second/greeting-results.json" --target blasto-worker
```

Read the checks in command order. **`free` fails in the first cart and passes in the second.** The second greeting fails `visit`. In the first greeting, the wrong request number for `head` skips all four examples (exit 1). Even the 200 for `visit` is unchecked.

Restore request 4 for `head` in the first copy and run the command again. Now `visit` passes in the first run, so its failure in the second run is new. The first cart still fails `free` (exit 4). Restore its total to 0 and only the second `visit` fails (exit 4). Restore that status to 200 and all 16 examples pass (exit 0).

### Which results count after a greeting revision?

Both carts still count. Even a greeting that passed needs a fresh report for the new revision.

Start with [two fresh copies of the sample reports](#check-two-website-runs-together). Change just two `actual` values. Set `free` to 1 in the first cart and `visit` to 503 in the second greeting. Copy the draft too.

```sh
cp spec/website/greeting.blastospec "$first/draft.json"
```

In `draft.json`, change only `revision` from 1 to 2. Keep `version` at 2 and both greeting reports at revision 1.

```sh
target/release/blasto spec check spec/website/cart.blastospec --results "$first/cart-results.json" --target blasto-browser \
  --also "$first/draft.json" --results "$first/greeting-results.json" --target blasto-worker \
  --also spec/website/cart.blastospec --results "$second/cart-results.json" --target blasto-browser \
  --also "$first/draft.json" --results "$second/greeting-results.json" --target blasto-worker
```

Expect **7 passes, 1 failure and 8 skipped greetings** (exit 1). The first cart fails `free` and the second passes it. Neither greeting report can tell you whether `visit` works under revision 2. To see the old results, replace both `"$first/draft.json"` paths with `spec/website/greeting.blastospec`. Now the first `free` and the second `visit` fail (exit 4).

Review the draft separately.

```sh
target/release/blasto spec check "$first/draft.json" --against spec/website/greeting.blastospec
```

Expect `review-needed` and `Changed revision from 1 to 2.` (exit 3). Even a matching report for the new revision cannot approve it. Keep the old reports intact and measure again if the owner adopts the draft.

### Does a wider request limit change which results count?

Yes. Both greeting reports record a maximum request ID of 4. Raising that limit to 5 makes both reports stale, even though all four examples still fit.

Use the [same copies](#which-results-count-after-a-greeting-revision). In `$first/draft.json`, put `revision` back to 1 and change `inputs.request.max` from 4 to 5. Leave the reports alone. Run the four checks together again. The first cart still fails `free` and the second passes it. All eight greetings are skipped (exit 1).

Check one report on its own, then compare the draft with the original.

```sh
target/release/blasto spec check "$first/draft.json" --results "$first/greeting-results.json" --target blasto-worker
target/release/blasto spec check "$first/draft.json" --against spec/website/greeting.blastospec
```

The first command flags a difference in the report (exit 1). The second shows `Changed input request from 1 through 4 request_id to 1 through 5 request_id.` (exit 3). The website test still uses four fixed request IDs. The draft adds no fifth example. The owner decides whether to add one.

### What if only the expected visit status changes?

Both greeting reports still count. The first visit returned 200 (success) and the second returned 503 (service unavailable). Changing the answer in a copy can make the second visit pass without fixing the greeting.

Start with [two fresh copies of the sample reports](#check-two-website-runs-together). Set `actual` for `free` to 1 in the first cart and for `visit` to 503 in the second greeting. Copy the draft with `cp spec/website/greeting.blastospec "$first/draft.json"`. In that copy, change only `expected` for `visit` from 200 to 503. Keep revision 1 and all request IDs and limits.

Run the [four checks that use the draft](#which-results-count-after-a-greeting-revision). **14 pass, 2 fail and none are skipped** (exit 4). The first cart still fails `free` and the second passes it. Now the first greeting fails `visit` and the second passes it.

Check the second greeting alone, then use `--against` to compare the draft with the original first.

```sh
target/release/blasto spec check "$first/draft.json" --results "$second/greeting-results.json" --target blasto-worker
target/release/blasto spec check "$first/draft.json" --against spec/website/greeting.blastospec \
  --results "$second/greeting-results.json" --target blasto-worker
```

The first check passes all four greetings (exit 0). The second stops for review (exit 3) with `Changed example visit from (request=1 → 200) to (request=1 → 503).` Only the owner can decide whether that change makes sense.

### What if only the visit rule is reworded?

Rewording the rule gives the same results as the original draft. The visit that returned 200 passes and the one that returned 503 fails. The owner still gets to review the edit.

Keep the [two runs from the previous example](#what-if-only-the-expected-visit-status-changes). Copy the original draft again with `cp spec/website/greeting.blastospec "$first/draft.json"` to restore the expected status of 200. In that copy, change only `rule` for `visit` to `"A normal GET request returns HTTP 200."`.

Run the [four checks together](#which-results-count-after-a-greeting-revision). Only the first cart’s `free` and the second greeting’s `visit` fail. **14 pass, 2 fail and none are skipped** (exit 4).

Compare the wording with the original, using the first greeting’s passing report.

```sh
target/release/blasto spec check "$first/draft.json" --against spec/website/greeting.blastospec \
  --results "$first/greeting-results.json" --target blasto-worker
```

Expect `review-needed` and `Changed rule text for example visit.` (exit 3). The checker quotes neither version. Read the two files to decide whether they mean the same thing.

### What if only the visit ID changes?

The checker skips both old greeting reports. It needs one result for each example ID, even when the request and expected status stay the same.

Start with [two fresh copies of the sample reports](#check-two-website-runs-together). Set `actual` for `free` to 1 in the first cart and for `visit` to 503 in the second greeting. Copy the draft with `cp spec/website/greeting.blastospec "$first/draft.json"`. In the draft copy, change only `"id": "visit"` to `"id": "welcome"`.

Run the [four checks together](#which-results-count-after-a-greeting-revision). Expect **7 passes, 1 failure and 8 skipped greetings** (exit 1). The first cart fails `free` and the second passes it. Both greeting checks skip `welcome`, `override`, `post` and `head`.

Check the first greeting on its own, then compare the draft with the original.

```sh
target/release/blasto spec check "$first/draft.json" --results "$first/greeting-results.json" --target blasto-worker
target/release/blasto spec check "$first/draft.json" --against spec/website/greeting.blastospec
```

The first command reports `Unknown or repeated result ID.` (exit 1). The second asks for review (exit 3) with `Removed visit (request=1 → 200).` and `Added welcome (request=1 → 200).`

The website test still calls request 1 `visit`. If the owner adopts the new ID, update the test and measure again. Keep the old reports intact.

## Check tour seats with the cart and greeting

Three guests and a guide need four seats, even when the guide rides free. Try the [three tour bookings](../spec/README.md#check-tour-seats-with-the-cart-and-greeting) alongside the eight examples above. Use Node 24 and the source build to replay the saved reports.

```sh
node spec/check-website.mjs --reports spec/website --tour blasto-native
node spec/check-website.mjs --reports spec/website --tour blasto-wasi
```

Expect **11 passes** each time. Both commands read `cart-results.json` and `greeting-results.json`. The first adds [the native counts](website/tour-blasto-native.blastospec) and the second adds [the WASI counts](website/tour-blasto-wasi.blastospec). The helper shows the summary only when the native and Node checkers agree on the results and exit code.

In a copy of the folder, change `actual` for `one-guide` to 3 in `tour-blasto-native.blastospec`. Use that folder after `--reports`. Only the native run should fail `one-guide` (exit 4). Move that report aside and all three native tour examples stay skipped (exit 1). The cart and greeting still pass.

Choose either `--tour` or `--restaurant` for a replay. Without either option, the helper still checks the cart and greeting and lists the restaurant examples as skipped.

### Which build missed the guide?

The same trip can pass on your computer and fail on WebAssembly. Use `--tour both` to check the cart and greeting once and the three bookings on each build. Try the saved reports or measure all four reports yourself.

```sh
work=$(mktemp -d)
cp spec/website/cart-results.json spec/website/greeting-results.json spec/website/tour-blasto-*.blastospec "$work/"
node spec/check-website.mjs --reports "$work" --tour both
```

Expect **14 passes**. The last two checks use the same tour draft and example IDs. Read their `target` fields to tell them apart.

In your copy of `tour-blasto-wasi.blastospec`, change `actual` for `one-guide` from 4 to 3. Run the last command again. Look for `one-guide` under `passed` for `blasto-native` and under `failed` for `blasto-wasi`. The other 13 examples pass (exit 4).

Move `tour-blasto-native.blastospec` out of that folder and repeat. Both reports were requested, so the missing one is invalid (exit 1). Its three examples stay skipped. The WASI failure remains visible. To check just the WASI report with the cart and greeting, use `--tour blasto-wasi`. For [both restaurant targets](#check-all-six-restaurant-reports-together), use `--restaurant both` in a separate check.

### Did both builds miss the same seat?

Two builds can agree and still leave the guide behind. Compare the three tour bookings by ID with Node 24 and the local source build. This command only needs the two tour reports.

```sh
work=$(mktemp -d)
cp spec/website/tour-blasto-*.blastospec "$work/"
node spec/check-website.mjs --compare-tour "$work"
```

Expect three passes each under `native` and `wasi`. Both `sameFailure` and `different` start empty. In your copies of `tour-blasto-native.blastospec` and `tour-blasto-wasi.blastospec`, try these changes to `actual`. Run the last command after each change.

| Native | WASI | `sameFailure` | `different` |
| --- | --- | --- | --- |
| 3 for `one-guide` | 3 for `one-guide` | `one-guide` | empty |
| 3 for `one-guide` | 2 for `one-guide` | empty | `one-guide` |
| 3 for `one-guide` | Restore 4 for `one-guide` and set `two-guides` to 5 | empty | `one-guide`, `two-guides` |

Each row fails the [tour rule](website/tour.blastospec) (exit 4). Read each build’s `failed` list to see which booking to fix. A missing report, wrong target or changed input skips all three bookings on that build (exit 1). The other check stays visible. Both comparison lists stay hidden until both reports are valid.

Keep the parent folders trusted and the two reports unchanged during the check. A linked folder or linked report stops the comparison. The summary omits paths, inputs and seat counts. It cannot establish when either build ran.

### Find mistakes in all four reports

Look for a charge on a free item, a greeting that accepts a visitor’s clock setting and two trips with too few seats. Start with fresh copies of the saved reports.

```sh
work=$(mktemp -d)
cp spec/website/cart-results.json spec/website/greeting-results.json spec/website/tour-blasto-*.blastospec "$work/"
```

In your copies, change only `actual` for these examples.

| Report | Example and new value |
| --- | --- |
| `cart-results.json` | `free` → 1 |
| `greeting-results.json` | `override` → 200 |
| `tour-blasto-native.blastospec` | `one-guide` → 3 |
| `tour-blasto-wasi.blastospec` | `one-guide` → 3 and `two-guides` → 5 |

```sh
node spec/check-website.mjs --reports "$work" --tour both
node spec/check-website.mjs --compare-tour "$work"
```

Expect **9 passes and 5 failures**. Each report fails the same examples it would fail alone. Both builds miss the seat for `one-guide`, so it counts twice. Only WASI misses a seat for `two-guides`. The tour comparison lists `one-guide` under `sameFailure` and `two-guides` under `different`. Both commands exit 4.

Now replace your WASI copy with a copy of the native report. Both commands exit 1 because the target is wrong. The group skips all three WASI bookings and still shows the other three failures. The comparison hides both lists until you supply a valid WASI report.

### Check two carts alongside the greeting and both tours

An offline cart can charge for a free item while the browser charges for an empty cart. Both reports use `blasto-browser`. Check them in one command and use their positions to tell them apart.

Start with copies of the sample data. These stand in for two independent measurements.

```sh
offline=$(mktemp -d)
browser=$(mktemp -d)
cp spec/website/cart-results.json "$offline/"
cp spec/website/cart-results.json "$browser/"
cp spec/website/tour-blasto-wasi.blastospec "$offline/"
```

In the offline copies, set `actual` to 1 for `free` and to 3 for `one-guide`. In the browser copy, set `actual` to 1 for `empty`.

```sh
target/release/blasto spec check spec/website/cart.blastospec --results "$offline/cart-results.json" --target blasto-browser \
  --also spec/website/greeting.blastospec --results spec/website/greeting-results.json --target blasto-worker \
  --also spec/website/tour.blastospec --results spec/website/tour-blasto-native.blastospec --target blasto-native \
  --also spec/website/tour.blastospec --results "$offline/tour-blasto-wasi.blastospec" --target blasto-wasi \
  --also spec/website/cart.blastospec --results "$browser/cart-results.json" --target blasto-browser
node spec/check-website.mjs --compare-cart "$offline" "$browser"
```

Expect **15 passes and 3 failures** in the group. The first cart fails `free`, WASI fails `one-guide` and the last cart fails `empty`. Swap just the two cart paths and their failures switch places. The separate cart comparison lists `empty` and `free` under `different`. Both commands exit 4.

In the browser copy, change the input price for `four` from 7 to 8. Run the original commands again. Both exit 1. The group skips all four browser examples, including `empty`. The offline and WASI failures stay visible. The comparison hides `different` until both cart reports are valid.

#### What if both carts charge for the free item?

Replace the browser copy with your edited offline cart. In the five-report command above, change the greeting path to `"$offline/greeting-results.json"` and leave that file missing.

Expect **11 passes, 3 failures and 4 skipped examples**. Both carts fail `free`. Only WASI fails `one-guide`. The missing report makes the group invalid (exit 1) and skips all four greetings. Run the cart comparison again. Both carts made the same mistake, so `different` is empty even though the comparison exits 4.

Now shorten the greeting part of the group to `--also spec/website/greeting.blastospec`. The same four greetings stay skipped. With no greeting report requested, the three failures determine the exit code (4).

#### What changes when you fix one cart?

Use the five-report command again with `--results "$offline/greeting-results.json" --target blasto-worker`. Leave that file missing. In `"$browser/cart-results.json"`, change only the `actual` total for `free` back to 0.

Expect **12 passes, 2 failures and 4 skipped greetings** (exit 1). Only the offline cart fails `free`. Only WASI fails `one-guide`. Run the cart comparison again. It now lists `free` under `different` (exit 4).

Restore the greeting with `cp spec/website/greeting-results.json "$offline/"` and repeat the same five-report command. All four greetings pass, bringing the total to **16 passes and 2 failures** (exit 4). The same cart and booking still fail.

#### Check all eight reports

The offline cart still charges for a free item and the WASI tour still misses a seat. In this example, the restaurant also allows a test build before the owner approves it.

Extend the [five-report command](#check-two-carts-alongside-the-greeting-and-both-tours) with three more `--also` entries for `spec/website/growth-reserve.blastospec`, `spec/website/growth-build.blastospec` and `spec/website/steakhouse.blastospec`. Pair each with its own `--results` and `--target` from one [restaurant column](#include-the-restaurant). Eight reports fill the group.

Try the [offline tests](test.mjs) with Node 24 and the source build. They use copies of sample data and synthetic restaurant results. No app build starts.

```sh
BLASTO_SPEC_TEST_CLI=target/release/blasto node --test --test-name-pattern="eight reports" spec/test.mjs
```

Expect three passing tests. Each compares the individual results with the group in both orders. In the first test, all 29 examples pass before the test introduces the three mistakes.

| What the checker can read | Passed | Failed | Skipped | Exit |
| --- | ---: | ---: | ---: | ---: |
| No greeting file and a bad final ID in the build report | 19 | 2 | 8 | 1 |
| Build report restored | 22 | 3 | 4 | 1 |
| Greeting restored too | 26 | 3 | 0 | 4 |

The first row still shows `free` for the offline cart and `one-guide` for WASI. All four build examples stay skipped until the last ID is valid. Then `pending` fails again. Restoring the greeting brings back four passes.

#### Swap the Reserve and build reports

The second test starts with fresh copies. Both carts now make mistakes. The offline cart charges for a free item (`free`), the browser charges for an empty cart (`empty`) and WASI still misses a guide (`one-guide`).

Swap the two restaurant reports with four examples each. Both say `blasto-native`, but each belongs to a different rule. The checker skips all eight examples and still shows the three failures above.

| Reports back in the right place | Passed | Failed | Skipped | Exit |
| --- | ---: | ---: | ---: | ---: |
| Neither | 18 | 3 | 8 | 1 |
| Reserve only | 22 | 3 | 4 | 1 |
| Build only | 21 | 4 | 4 | 1 |
| Both | 25 | 4 | 0 | 4 |

The build report shows a fourth failure, `pending`. If the final example uses the wrong approval input, the checker skips the entire build report again. A skipped example tells you nothing about whether the app passed.

#### Restore a stale cart and a missing Reserve report

In the third test, the last price in one cart report differs from the price in the spec. The Reserve file is missing. The checker skips all four examples in each of those reports. It still finds the other cart’s mistake, the missed guide on WASI and the failed `pending` example.

| Reports restored | Passed | Failed | Skipped | Exit |
| --- | ---: | ---: | ---: | ---: |
| Neither | 18 | 3 | 8 | 1 |
| Cart only | 21 | 4 | 4 | 1 |
| Reserve only | 22 | 3 | 4 | 1 |
| Both | 25 | 4 | 0 | 4 |

Restoring the price brings back the cart failure. It’s `free` when the offline report was stale and `empty` when the browser report was stale. The group summary leaves out prices, totals and file paths.

### Check both builds when the greeting report is missing

You can still tell whether both builds missed the guide. Copy the cart and tour reports into a fresh folder. Leave out `greeting-results.json`.

```sh
work=$(mktemp -d)
cp spec/website/cart-results.json spec/website/tour-blasto-*.blastospec "$work/"
```

In both tour copies, change `actual` for `one-guide` from 4 to 3. Check the whole group, then compare just the tour reports.

```sh
node spec/check-website.mjs --reports "$work" --tour both
node spec/check-website.mjs --compare-tour "$work"
```

The group has **8 passes, 2 failures and 4 skipped examples**. All four cart totals pass. The group requested a greeting report and could not find it, so `blasto-worker` shows `invalid` and the group exits 1. Both `blasto-native` and `blasto-wasi` fail `one-guide` and pass the other two bookings.

The tour comparison lists `one-guide` under `sameFailure` (exit 4). Change only the WASI count to 2 and repeat both commands. The group still shows the same failed IDs. The comparison moves `one-guide` to `different` because the two wrong counts now disagree.

### Find a missed seat when the cart report is incomplete

Three free items cost zero. If the cart report leaves out the price, a zero total alone cannot show that the cart used the right inputs. You can still catch a missed seat on the tour.

In a new temporary folder, make two copies of the saved reports.

```sh
work=$(mktemp -d)
cp spec/website/cart-results.json "$work/cart.json"
cp spec/website/tour-blasto-native.blastospec "$work/tour.json"
```

In the `free` result in your cart copy, remove `"price": 0,` and leave the total at zero. In your tour copy, change `actual` for `one-guide` from 4 to 3. Leave out the greeting report.

```sh
target/release/blasto spec check spec/website/cart.blastospec --results "$work/cart.json" --target blasto-browser \
  --also spec/website/greeting.blastospec \
  --also spec/website/tour.blastospec --results "$work/tour.json" --target blasto-native
```

Expect `invalid` (exit 1). All four cart examples stay skipped because the report is invalid. All four greeting examples stay skipped because no report was supplied. **Only `one-guide` fails** and the other two trips pass. Check the cart alone to see `Missing input price for example free.`

Restore the cart copy and run the group again. The tour still fails (exit 4). Restore the tour copy too and seven examples pass. The four greetings still need a report (exit 2).

### Count only the guides on board

Four guests book a trip. Two guides are assigned. If one guide rides and the other meets the group at the museum, **reserve five seats**. The [new draft](tour-riders.blastospec) keeps the guests and assignments the same for three trips. When zero, one or two guides ride, the group needs four, five or six seats.

The [website draft](website/tour.blastospec) counts guides already on board as `staff`. This separate draft records both `assigned` and `riding`. Try the [Python runner](measure.py) with Python 3.11+ and the source build above.

```sh
work=$(mktemp -d)
target/release/blasto spec check spec/tour-riders.blastospec --plan | python3 -I spec/measure.py > "$work/riders.json"
target/release/blasto spec check spec/tour-riders.blastospec --results "$work/riders.json" --target python
target/release/blasto spec check spec/website/cart.blastospec --results spec/website/cart-results.json --target blasto-browser \
  --also spec/website/greeting.blastospec --results spec/website/greeting-results.json --target blasto-worker \
  --also spec/tour-riders.blastospec --results "$work/riders.json" --target python \
  --also spec/website/tour.blastospec --results spec/website/tour-blasto-native.blastospec --target blasto-native
```

Expect three passes alone and 14 together. Leave off the last `--also` and its preceding backslash to check 11. To try the mistake of counting every assigned guide, set all three `actual` values in your local `riders.json` to 6. Only `no-guides-riding` and `one-guide-riding` should fail (exit 4). A stale input or wrong target skips all three rider examples (exit 1).

Version 2 checks each input’s range independently. The Python runner also stops without a report if more guides ride than were assigned. These examples leave the original website rule and its reports unchanged.

### Check the return trip

One guide rides out and both ride back. The same four guests and two assigned guides need **five seats out and six back**. These are two calls with different values for `riding`. A correct count on the way out tells you nothing about who will ride back.

Compare the Python report above with the [native](website/tour-riders-blasto-native.blastospec) and [WASI](website/tour-riders-blasto-wasi.blastospec) results from the [seat calculation](website/tour-riders.blasto).

```sh
for build in blasto-native blasto-wasi
do
  target/release/blasto spec check spec/tour-riders.blastospec \
    --compare python "$work/riders.json" "$build" "spec/website/tour-riders-$build.json"
done
```

Expect `examples-match` twice, with three examples each time. In a local copy of the WASI report, change `actual` for `both-guides-riding` from 6 to 5. Compare that copy with Python. Only `both-guides-riding` should fail (exit 4). If you copy the outward value of `riding` too, the report has the wrong inputs (exit 1).

Run `BLASTO_SPEC_TEST_CLI=target/release/blasto node --test spec/test.mjs` to check the saved reports individually and together. The [offline helper](check-riders.mjs) runs Python and both checkers. Its grouped summary shows which examples passed, failed or were skipped. Keep the detailed comparisons local because they include inputs and answers on a mismatch. A saved report cannot establish who ran a program.

### When the return count is unknown

If neither guide rides back, the four guests need **four seats**. Use `0` for `riding` only when the operator confirms that neither guide will ride. The Python runner stops without a report if the plan leaves out `riding`.

In a fresh copy of the [WASI report](website/tour-riders-blasto-wasi.json), remove `, "riding": 0` from the `no-guides-riding` result. Leave its total at 4. Save the copy as `$work/unknown.json` beside the original Python report.

```sh
target/release/blasto spec check spec/tour-riders.blastospec --results "$work/unknown.json" --target blasto-wasi
target/release/blasto spec check spec/tour-riders.blastospec --results "$work/riders.json" --target python \
  --also spec/tour-riders.blastospec --results "$work/unknown.json" --target blasto-wasi
```

Both checks exit 1. The first says `Missing input riding for example no-guides-riding.` You get the same message with `--compare`. The group skips all three WASI examples and still shows the three Python passes.

## Compare the browser and offline carts

Does the page show the same total as the local WebAssembly runner? For three free items, both should show zero. If both charge a dollar, both should fail.

**Source preview after 0.5.0.** Use Node 24 and the source build above. Keep the offline website measurements in `$reports`. Set `$browser` to a different folder containing a separate measurement of the [four cart examples](website/cart.blastospec) through the form. Each folder needs a `cart-results.json` in the [sample format](website/cart-results.json). Both use the target `blasto-browser`.

```sh
node spec/check-website.mjs --compare-cart "$reports" "$browser"
```

Expect `examples-match`, four passed IDs each under `offline` and `browser`, and an empty `different` list. The native and Node checkers each check both reports against the [same draft](website/cart.blastospec). The helper shows the results only if their summaries and exit codes agree.

- A wrong total fails its example (exit 4). `different` lists the IDs where the two totals differ. A shared mistake appears under both `failed` lists even if `different` is empty.
- A stale input, wrong target or missing report skips all four cases for that measurement (exit 1). The other result stays visible. There is no `different` list until both reports are valid.

Use two separate regular files. Keep the files and their parent folders trusted and unchanged during replay. A linked folder, linked file or repeated file stops the comparison. The summary omits paths, inputs and totals. It cannot prove where or when either measurement was made.

## Replay reports across all five website rules

Use Node 24 and the source build above. Start with the saved cart and greeting reports.

```sh
reports=spec/website
node spec/check-website.mjs --reports "$reports"
```

Expect eight passes. The eleven examples for Reserve, private test builds and table confirmations stay **skipped** (`partial`, exit 2).

The helper gives the native and Node checkers the same five rules. It shows one summary if their exit codes and results agree. It reads `cart-results.json` for `blasto-browser` and `greeting-results.json` for `blasto-worker`. A requested report that is missing or stale makes the check invalid (exit 1). All examples for that rule stay skipped. Other checks still run. A wrong answer shows up under `failed` (exit 4 for valid reports). Run a rule alone for details. If either checker cannot run or their results differ, the helper stops without showing passes.

Use a trusted local path and regular files. The helper rejects a symbolic link for the folder itself. It trusts the parent directories. Keep the files unchanged during replay. The helper skips unrelated files and leaves paths, inputs and answers out of the summary. Replay cannot establish when the programs ran or who ran them.

### Include the restaurant

For an offline example, combine the saved cart and greeting reports with the sample native restaurant reports.

```sh
reports=$(mktemp -d) || exit 1
cp spec/website/cart-results.json spec/website/greeting-results.json ai/restaurant/*.json "$reports/"
```

The sample includes the native column. Supply the WASI column from a separate run to compare builds.

| Rule | Growth or table test | Native report | WASI report |
| --- | --- | --- | --- |
| Reserve | Growth | `blasto-native-reserve.json` | `blasto-wasi-reserve.json` |
| Private build | Growth | `blasto-native-build.json` | `blasto-wasi-build.json` |
| Confirmations | Table | `blasto-native.json` | `blasto-wasi.json` |

Select one column with `--restaurant`. For WASI, use `blasto-wasi` in place of `blasto-native`.

```sh
node spec/check-website.mjs --reports "$reports" --restaurant blasto-native
```

The sample has 16 passes and three deliberate failures (`unchecked`, `pending` and `two`, exit 4). A clean run has 19 passes and exits 0. Without `--restaurant`, the helper skips the restaurant rules. A skipped build means there was no check. A failed `pending` example means the program allowed a build in the example without approval. Neither outcome grants permission to start a real build.

### Check all six restaurant reports together

Did both versions wait for approval and confirm the last table just once? With [all eight passing reports](#include-the-restaurant) in the same folder, run one check.

```sh
node spec/check-website.mjs --reports "$reports" --restaurant both
```

Expect 30 passes (exit 0). The cart and greeting come first, followed by Reserve, the private build and confirmations on native, then the same three on WASI. This fills the [eight-report limit](#check-both-website-rules-together). Run `--tour both` separately.

Try these changes in a copy of the folder. Set `reports` to the copy and repeat the command after each step.

1. In `blasto-wasi-build.json`, change `actual` for `pending` to 1. In `blasto-wasi.json`, change `actual` for `two` to 0. Both examples fail (exit 4).
2. In `blasto-native-reserve.json`, change `inputs.verified` for `ready` to 0. All four native Reserve examples are skipped. Both WASI failures remain visible (exit 1).
3. Move `blasto-wasi.json` out of the folder. Seven examples are now skipped and `pending` still fails (exit 1). Put the file back to see both failures again.
4. Restore the three original files. All 30 examples pass again.

#### Did both versions miss the last table?

Two parties ask for the last table. The [draft](website/steakhouse.blastospec) expects one confirmation in total. If both versions report zero, both fail `two`, even though they agree. This example checks a count in one call. It cannot book a table.

Set `reports` to a fresh copy of the folder. Repeat [the same command](#check-all-six-restaurant-reports-together) with `--restaurant both` after each change.

1. Set `actual` for `two` to 0 in both `blasto-native.json` and `blasto-wasi.json`. Set `actual` for `pending` to 1 in `blasto-native-build.json`. Look for three failures (exit 4).
2. Restore either confirmation file. Only the other version still fails `two`. The native build still fails `pending` (exit 4).
3. In the restored file, try 2 confirmations for `two`. That exceeds the limit of 1. All three examples in that file are skipped. The other two failures remain visible (exit 1). A missing file or a stale input such as 1 request for `two` has the same effect.
4. Restore both confirmation files. Only `pending` fails (exit 4). Restore the build report for 30 passes (exit 0).

#### What if the confirmation files get swapped?

Start with a fresh copy of the eight reports. In `blasto-wasi.json`, set `actual` for `two` to 0. In `blasto-wasi-build.json`, set `actual` for `pending` to 1. Save a copy of both confirmation files outside the folder **after** making these edits.

Repeat [the folder check](#check-all-six-restaurant-reports-together) with `--restaurant both` after each step. Leave the target names inside the files alone.

| Step | Native confirmations | WASI confirmations | Exit |
| --- | --- | --- | --- |
| Swap the names of `blasto-native.json` and `blasto-wasi.json` | 3 skipped | 3 skipped | 1 |
| Copy back just the saved `blasto-wasi.json` | 3 skipped | 2 pass, `two` fails | 1 |
| Copy back the saved `blasto-native.json` too | 3 pass | 2 pass, `two` fails | 4 |

The WASI build still fails `pending` at every step. After the second step both files contain the same WASI results. The checker accepts them only in `blasto-wasi.json`. A matching target name alone cannot prove which program ran.

#### What if one Reserve report is stale?

One version shows Reserve too soon. The other hides a verified link. Set `reports` to a fresh copy of the eight reports. Repeat [the folder check](#check-all-six-restaurant-reports-together) with `--restaurant both` after each step.

1. Set `actual` for `unchecked` to 1 in `blasto-wasi-reserve.json` and `actual` for `pending` to 1 in `blasto-native-build.json`. Both examples fail (exit 4).
2. In `blasto-native-reserve.json`, set `actual` for `ready` to 0 and `inputs.has_link` for `missing` to 1. The checker skips all four native Reserve examples because the input is stale. WASI still fails `unchecked` and the native build fails `pending` (exit 1).
3. Change only `inputs.has_link` back to 0. Native now fails `ready` for hiding the verified link. Both earlier failures remain (exit 4).
4. Restore both original Reserve files. Only `pending` fails (exit 4). Restore the build file for 30 passes (exit 0).

### Check both restaurant test builds

Did either version allow a private build too soon? Use the [saved restaurant reports](#include-the-restaurant) to check the same rule twice.

```sh
rule=spec/website/growth-build.blastospec
target/release/blasto spec check "$rule" --results "$reports/blasto-native-build.json" --target blasto-native \
  --also "$rule" --results "$reports/blasto-wasi-build.json" --target blasto-wasi
```

Expect four passes per target (exit 0). In a fresh folder, copy just the native build report. Change `actual` for `pending` to 1 in that copy and set `reports` to the new folder. Repeat the check.

The native report fails `pending`. All four WASI examples are skipped because the file is missing (exit 1). Copy in the original WASI report and those four pass. The native failure remains (exit 4). Restore the native file to pass all eight again.

The [offline test](test.mjs) also switches the targets. A stale final input hides the earlier failure in that report. If the restaurant showed Reserve before verifying a link, `unchecked` still fails in the separate Reserve report, even when the build report for that target is missing.

### Run a checker directly

For the same five rules with just two sample reports, run the Node 24 reference checker.

```sh
reports=spec/website
node spec/check.mjs spec/website/cart.blastospec --results "$reports/cart-results.json" --target blasto-browser \
  --also spec/website/greeting.blastospec --results "$reports/greeting-results.json" --target blasto-worker \
  --also spec/website/growth-reserve.blastospec --also spec/website/growth-build.blastospec --also spec/website/steakhouse.blastospec
```

Expect `partial` and exit 2. Replace `node spec/check.mjs` with `target/release/blasto spec check` to see the same summary from the source build. Try the greeting report in place of the cart report. Expect `invalid` and exit 1. The four cart examples stay skipped and all four greeting examples still pass.

## Check three shop rules

Does the shop look up prices, apply discounts and total a cart correctly? Check the three rules together. Each keeps its own examples. If the shop charges a cent for an empty order, `empty` can fail in the [discount rule](shop.blastospec) while it still passes in the [cart](cart.blastospec).

With the source build above and Python 3.11+, run these commands from the repository root. The [Python runner](measure.py) measures each rule separately.

```sh
work=$(mktemp -d)
for rule in catalog shop cart; do
  target/release/blasto spec check "spec/$rule.json" --plan | python3 -I spec/measure.py > "$work/$rule.json"
done
target/release/blasto spec check spec/catalog.blastospec --results "$work/catalog.json" --target python \
  --also spec/shop.blastospec --results "$work/shop.json" --target python \
  --also spec/cart.blastospec --results "$work/cart.json" --target python
```

Expect `examples-match` with three price lookups, two discount calculations and three cart totals. Remove just `--results "$work/shop.json" --target python` to skip the two discounts. The other six examples still pass. Expect `partial` and exit 2. This checks the saved examples for each rule. It cannot tell whether the app connects those rules correctly at checkout.

## Check a saved result

The examples below use the compiled checker. The separate Python and JavaScript tools that measure apps still need their own runtimes. Developers can run the same checks with the Node 24 reference implementation by replacing `target/release/blasto spec check` with `node spec/check.mjs`.

```sh
target/release/blasto spec check spec/room.blastospec
target/release/blasto spec check spec/room.blastospec --results spec/room-results-v2.json --target python
```

The first command reports `valid` for the file alone. The second checks the [sample report](room-results-v2.json) for the target you chose. Expect `{"state":"examples-match","target":"python","examples":2}`. This covers two cases. It cannot tell you who ran the program or when.

## Measure a program

Here is a [Python example](measure.py). Use Python 3.11+ for this exercise. The migration example and tests also use Python’s standard `sqlite3` module. The checker and the runner are separate programs. The checker never runs code from a file it checks.

```sh
work=$(mktemp -d)
target/release/blasto spec check spec/room.blastospec --plan > "$work/plan.json"
python3 -I spec/measure.py < "$work/plan.json" > "$work/report.json"
target/release/blasto spec check spec/room.blastospec --results "$work/report.json" --target python
node --test spec/test.mjs
```

Open the plan. It tells the runner to try 0 and 2 guests. The teacher's answers and rule text stay out of it. Python calculates the seats left and returns a report. Both examples should match.

For another language, write a trusted runner that reads the same plan. Choose the program and target outside the data files. Check the operation and compare the declared ranges with the implementation's own limits. Record the actual arguments passed to the program, then its result. Stop on unsupported operations or failed calls. Never fill missing inputs from the spec after a run. Keep one report per target and select the expected target independently when checking it.

## Protect a decision

Compare against the approved spec from a trusted commit. For practice, use a copy.

```sh
work=$(mktemp -d)
cp spec/room.blastospec "$work/candidate.json"
target/release/blasto spec check "$work/candidate.json" --against spec/room.blastospec --results spec/room-results-v2.json --target python
```

The copy matches. Change only the second example's `guests` from 2 to 3 in the copy. Repeat the last command. The checker stops before reading the report and asks for review.

```text
Changed example two from (guests=2 → 3) to (guests=3 → 3).
```

Try the old report without `--against` on that copy. It fails with `Different inputs for example two. Report used guests=2, spec requires guests=3.` Run a new plan for the copy and Python returns 2 seats. That is now a **mismatch** with the saved answer of 3. None of these steps updates a decision.

Use `--against` both when making the plan and when checking the report. It also catches changed rules, added or removed cases, units and bounds. Reordering cases or keys has no effect. Review differences locally with `--against` alone. Plans and proposal results omit the old and new answers.

Keep the baseline, checker and runner outside the proposed edit. Separate files alone cannot establish approval. Give each changed decision a fresh revision and have the owner review it before replacing the baseline.

## Leave a question open

```sh
target/release/blasto spec check spec/room.blastospec --proposal spec/room-proposal.json
```

[The question](room-proposal.json) asks what the app should show when all five seats are taken. Five arrivals leave zero seats. The demo says **Class full**. Should a sixth visitor also see an invitation to join a waiting list? This spec can check a seat count. The message needs a separate check.

A valid draft always returns `review-needed` with exit 3. A repeated ID, already covered input or stale revision fails validation. Use this check locally. Keep examples, plans and reports out of AI prompts. Treat question text as untrusted data. Only the owner decides the answer.

## Review a new rule

Suppose the teacher wants to record that one arrival leaves four seats. [This sample candidate](room-candidate.json) adds that case as revision 2. It is a review exercise. [Revision 1](room.blastospec) remains the baseline.

```sh
target/release/blasto spec check spec/room-candidate.json --against spec/room.blastospec
```

Expect exit 3 and two changes, `Changed revision from 1 to 2.` and `Added one (guests=1 → 4).` Even a matching report for all three examples cannot approve this change. The teacher still decides what to show a sixth visitor. If a person adopts the new revision, prepare fresh measurements and questions for it. An old draft or report is stale.

## Try a shop and a cart

A $5 order with 20% off costs $4. [The shop](shop.blastospec) uses two inputs. [The cart](cart.blastospec) also records units. Three items at five cents each cost fifteen cents. The cart uses the [migration example](../examples/migration/cart.blasto) with cents chosen for this exercise. Changing cents to dollars needs review even if the numbers stay the same.

```sh
work=$(mktemp -d)
for app in shop cart; do
  target/release/blasto spec check "spec/$app.json" --plan | python3 -I spec/measure.py > "$work/$app.json"
  target/release/blasto spec check "spec/$app.json" --results "$work/$app.json" --target python
done
```

Expect two matches for the shop and three for the cart. One price question stays open. Half of 101 cents is 50½ cents. [How should the shop round it?](rounding-proposal.json) The current program's choice cannot answer that for the owner.

```sh
target/release/blasto spec check spec/shop.blastospec --proposal spec/rounding-proposal.json
```

Expect `review-needed` and exit 3.

## Tell a free sample from an unknown item

A pottery studio sells a mug for $5 and gives away a sample of glaze. Someone asks for the price of an item the studio does not list. [The catalog example](catalog.blastospec) keeps the three answers separate.

| Item | Price in cents | Meaning |
| --- | --- | --- |
| 1 | `500` | The mug costs $5. |
| 2 | `0` | The sample is free. |
| 3 | `{"missing":true}` | The lookup succeeded and found no item. |

```sh
work=$(mktemp -d)
target/release/blasto spec check spec/catalog.blastospec --plan | python3 -I spec/measure.py > "$work/catalog.json"
target/release/blasto spec check spec/catalog.blastospec --results "$work/catalog.json" --target python
```

Expect three matches. In your copy of the [report](catalog-results.json), replace the last `{"missing":true}` with `0`. Repeat the last command. Expect `mismatch` for `item-3` and exit 4. Changing the spec to agree with this mistake would show `Changed example item-3 from (item=3 → missing) to (item=3 → 0).` when compared with the baseline.

A missing price is a result in its own right. A timeout, a failed query or an unsupported operation must stop the runner without a report. Keep a failed call separate from a successful lookup that found nothing.

## Check a migration

The studio is moving from a price history in SQLite to a Python lookup. The glaze sample once cost 200 cents and is now free. Both programs must still return zero for item 2 and a missing price for item 3. The SQLite example builds a synthetic history in memory, then switches to read-only queries. It opens no external database.

```sh
work=$(mktemp -d)
target/release/blasto spec check spec/catalog.blastospec --plan > "$work/plan.json"
python3 -I spec/measure.py --sqlite < "$work/plan.json" > "$work/old.json"
python3 -I spec/measure.py < "$work/plan.json" > "$work/new.json"
target/release/blasto spec check spec/catalog.blastospec --compare sqlite "$work/old.json" python "$work/new.json"
```

Expect `examples-match` for three items. To see a migration mistake, change the result for item 2 in the new report to 200. The comparison returns exit 4 and shows this row in `mismatches`.

```json
{"id":"item-2","inputs":{"item":2},"expected":0,"source":0,"candidate":200}
```

If both reports say 200, the check still fails. If only the old program is wrong, the difference is visible for review too. Keep these observations local. A difference tells you which decision to revisit. It cannot approve a change or tell you what a customer saw on a screen.

Use `--compare` with two distinct target IDs, each followed by its report file. Choose the targets yourself. Check against the same trusted spec and use `--against BASE` if that spec may have changed. Both reports must pass validation before any results are displayed. A target name alone cannot prove which program ran.

## Check a sequence of actions

Two guests arrive. The teacher clicks **Undo**. There should be one guest and four seats left. Resetting the class brings back all five seats. A broken Undo could go unnoticed if you looked only after the reset.

Try the [class](class-flow.blastospec) and [cart](cart-flow.blastospec) with the Python and [JavaScript](workflow-runner.mjs) examples. These are separate sample rules for review. The original class decisions and full-room question stay as they were.

```sh
work=$(mktemp -d)
for app in class cart; do
  spec="spec/$app-flow.json"
  target/release/blasto spec check "$spec" --plan > "$work/plan.json"
  python3 -I spec/measure.py < "$work/plan.json" > "$work/$app-python.json"
  node spec/workflow-runner.mjs "$work/plan.json" > "$work/$app-js.json"
  target/release/blasto spec check "$spec" --compare python "$work/$app-python.json" javascript "$work/$app-js.json"
done
```

Expect two matching scenarios per app. Each starts fresh. The second class starts with two guests. The cart tracks quantity even when the item is free.

In the class JavaScript report, change the first scenario's third step to show two guests and three seats left. Leave the reset alone. Check that report again.

```sh
target/release/blasto spec check spec/class-flow.blastospec --results "$work/class-js.json" --target javascript
```

Exit 4 points to the first wrong action. Here is the entry in `mismatches`.

```json
{"id":"morning","step":3,"action":"undo","inputs":{},"expected":{"state":{"guests":1},"output":4},"actual":{"state":{"guests":2},"output":3}}
```

Step 0 is the starting output. Steps 1 onward follow the order in the plan. A missing step, different starting values or different calls make the report invalid. Even a matching final state cannot excuse a mismatch along the way. Use `--against` as above to check for changes to the decisions themselves.

## Check the offline pottery page

You can also measure what the buttons do. This optional test needs the [Blasto source preview at `ce2ce47`](https://github.com/blastoinc/blasto/tree/ce2ce4723374ddc901a6ae152bb9ef42868cf797/examples/check-in) in a separate checkout. Use its local release build with Rust 1.88 and the WASI target. The released 0.5.0 CLI lacks the required exports. The Spec checkout needs Node 24, Playwright and Chromium for this test only. If using system Chromium, set `CHROMIUM_PATH` to its executable.

From the Spec checkout, set `BLASTO_DIR` to the absolute path of the trusted preview checkout. Use a freshly built file. **Only run a build whose source you trust.** This test executes the page's JavaScript and WebAssembly.

```sh
work=$(mktemp -d)
(cd "$BLASTO_DIR" && cargo build --release --locked && node examples/check-in/offline.mjs "$work/class.html")
target/release/blasto spec check spec/class-flow.blastospec --plan > "$work/plan.json"
python3 -I spec/measure.py < "$work/plan.json" > "$work/python.json"
node spec/measure-class-page.mjs "$work/plan.json" "$work/class.html" > "$work/page.json"
target/release/blasto spec check spec/class-flow.blastospec --compare python "$work/python.json" class-page "$work/page.json"
```

Expect two matching scenarios. [The page runner](measure-class-page.mjs) supplies the built document in memory to a fresh offline browser context per scenario. It clicks **Check in one** to set up the starting count. It reads the visible attendance and seats left, clicks the buttons and reloads for reset. It does not call the calculation directly or use a running web server.

For a regression test, use a disposable copy of the Blasto preview. In `examples/check-in/check-in.mjs`, replace `update(guests - 1)` with `update(guests)` in the Undo handler. Rebuild into a fresh file and repeat the comparison. Expect only `morning` step 3 to fail (exit 4). In a separate copy try `#status { opacity: 0 }` in `examples/check-in/room.css`. The runner should stop with exit 1 and no report.

This exercise checks numeric displays. An unavailable button, failed load or nonnumeric message stops measurement without a report. The sample scenarios stop short of a full class, so they never check the **Class full** message. The runner does not measure persistence, layout or accessibility.

## File format

### Single calls (versions 1 to 3)

- `version` describes each file's format. Use the same `operation` and positive `revision` across a decision, its plan, report and any draft. Keep the operation ID stable when adding examples. Use a new ID for an incompatible interface.
- A spec has a short `purpose`, up to 16 named `inputs`, one `output` and 1 to 64 `examples`. Each range has inclusive `min` and `max` between 0 and 4,294,967,295. Version 2 and 3 specs require a `unit` ID in every range. Version 1 specs omit units. No implicit conversions.
- An example has a unique `id`, a plain-language `rule`, exact named `inputs` and one `expected` result. The checker compares values. It cannot infer rules from prose.
- A plan carries the input and output ranges plus `cases` with just `id` and `inputs`. A measured report carries the ranges, a `target` ID and `results` with `id`, `inputs` and `actual` for every case. Use `--target` for one report or `--compare` for two. Ranges and arguments must match exactly.
- Spec versions 1 and 2 use version 2 plans and measured reports. Their results are integers. A version 3 spec uses a version 3 plan and report. All three files require a boolean `allowMissing` on the output range only. When true, `expected` and `actual` may also be exactly `{"missing":true}`. Null, an omitted value or a marker with extra fields is invalid. Inputs remain integers.
- During migration, version 1 specs still accept [older reports](room-results.json) without `--target`. These check answers by ID alone and warn on stderr. **They cannot detect stale arguments.** Use `--target` to require measured inputs and reject older reports.
- A proposal uses the spec's version, a new `scenario` ID, new `inputs` and a `question`. No answer or approval fields.

### Ordered actions (version 4)

- Use version 4 in the spec, plan and report. All three carry the same `operation`, positive `revision`, `state`, `actions` and `output`. Declare 1 to 16 named state fields, 1 to 16 actions and 0 to 16 named inputs per action. Each field, input and output needs unsigned integer limits and a unit as in version 2. Missing values and single-call proposals are unsupported.
- The spec adds a `purpose` and 1 to 16 `examples`. Each has a unique `id`, a `rule`, an `initial` state, the starting `expected` output and 1 to 32 `steps`. Each step has an `action`, its `inputs`, the resulting `state` and the `expected` output. Scenarios with the same starting values must agree until their calls differ. A complete sequence from the same starting values cannot appear twice.
- Plans contain `cases` with only `id`, `initial` and `steps` of `action` and `inputs`. Start each case independently. The report adds `target` and `results` to the interface. Return each case with the starting `actual` output and include the measured `state` and `actual` output on each step. Keep the ID, actual starting values, step order and exact calls. Stop on any failed action without emitting a partial report.
- The checker validates declared limits and compares observations. It has no built-in arithmetic for the class or cart. The example programs reject Undo at zero, extra arrivals at capacity and cart changes outside the quantity limits. These constraints describe the examples only.

### All files

Use UTF-8 JSON files up to 64 KiB. Keep text to one line and 240 characters. Names and IDs start with a lowercase letter and can contain lowercase letters, digits, hyphens and underscores up to 48 characters. Operation IDs also allow periods and can use 64 characters. Extra fields, duplicate keys, decimal notation and repeated example inputs fail.

Choose at most one of `--plan`, `--results REPORT`, `--compare SOURCE_ID SOURCE_REPORT CANDIDATE_ID CANDIDATE_REPORT` and `--proposal DRAFT`. Without `--against BASE`, the checker trusts the current spec.

| Exit | Meaning |
| --- | --- |
| 0 | Valid spec, plan ready or matching answers, depending on the command |
| 1 | Invalid data, incompatible report or command usage |
| 2 | With `--also`, at least one report matched, some were omitted and none failed |
| 3 | A decision changed or a question is pending |
| 4 | At least one valid report disagrees with a saved answer. See `mismatches` for workflows and comparisons, or `failed` for one single-call report. |

## Service & Cross-Repo Contract Specs (version 5)

**Deployment guidance for Option 2.** Keep one provider contract across [Worker, Node.js and local deployments](../docs/self-hosting.md). Keep storage choices and credentials outside the spec. Run the same requests against each adapter and compare status codes and response fields. For commercial services, include a suspended license case and verify that customer data stays intact. The contract checker compares declarations only.

A pottery website asks a class service how many seats are left. The two apps live in separate repositories. If the service renames `seats_left`, the website breaks. A contract check catches the mismatch before you release either app.

Each app keeps one JSON file. The class service lists what it [provides](examples/service-provider.blastospec). The website lists what it [consumes](examples/service-consumer.blastospec). This source preview needs Node 20 or later and nothing else to install. It is separate from the `blasto spec check` command, which reads versions 1 to 4.

From the repository root, check that both apps agree.

```sh
node spec/contracts.mjs check spec/examples/service-provider.blastospec spec/examples/service-consumer.blastospec
```

Expect `{"state":"contracts-match","services":["class-api","class-website"],"checked":1,"unresolved":[]}`. Rename `seats_left` in a copy of the service file and the same check lists a `missing-response-field`.

| What you want | Command |
| --- | --- |
| Check one file | `node spec/contracts.mjs check SPEC` |
| Check that several apps agree | `node spec/contracts.mjs check SPEC MORE...` |
| Also fail when a needed service has no file in the list | Add `--strict-all` |
| Find changes that could break existing callers | `node spec/contracts.mjs check SPEC --against BASE` |

Without `--strict-all`, services missing from the list appear under `unresolved` and do not fail the check. Use a separately approved copy as `BASE`. Results are always JSON. You can add `--json` to make that clear in a script.

With `--against`, adding an endpoint, a response field or an optional request field is safe. These changes are breaking:

- Removing an interface, capability, endpoint or response field.
- Changing an API version or the type of a response field.
- Requiring a new request field without a default, or making an optional one required.
- Changing `additive_only` or `supports_unupdated_clients` from true to false.

Review other edits yourself. The check does not flag changes to sign-in rules, envelopes, or removed or retyped request fields.

| Exit | Meaning |
| --- | --- |
| 0 | Valid file, matching contracts or only safe changes |
| 1 | Invalid file or command usage. See `errors`. |
| 3 | A breaking change. See `breaking_changes`. |
| 4 | The apps disagree. See `mismatches`. |

Files can be up to 256 KiB. Unknown fields, duplicate keys and repeated endpoints fail. The checker compares the files only. It never contacts a service, runs an app or calls a model, so test the running apps too.
