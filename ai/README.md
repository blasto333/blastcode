# Blasto AI · Ask about one missing case

Five people check in for a five-seat pottery class. **Zero seats are left.** The app says **Class full**. Should a sixth visitor also see an invitation to join a waiting list? The teacher decides.

The teacher saved two examples in Blasto Spec. An empty class has five seats left. After two arrivals, it has three. Spec checks the program’s reported counts against those examples. If the program reports four seats after two arrivals, Blasto AI points out the extra seat. If both counts match, the assistant can ask about a case the examples miss. This offline preview uses handwritten suggestions and fixed wording. No model runs.

## Ask about a tour

**Does the guide ride on the same bus?** The booking lists three paid tickets and a guide. If the guide meets the guests on site, three seats may be enough. If the guide rides with them, the bus needs four. Only the tour operator knows which trip this is.

Try four versions of the same booking from the repository root with Node 24.

```sh
node ai/tour.mjs open
node ai/tour.mjs onsite
node ai/tour.mjs decided
node ai/tour.mjs deferred
```

The first command prints `["Does the guide ride on the same bus?"]`. The others print `[]`. In those samples the guide meets the group on site, the owner already decided, or the owner wants to decide later. No answer is recorded.

### Two guides assigned, one riding

**How many of the two guides ride on the bus?** Four guests have two guides assigned. A “yes” to “Does a guide ride?” still leaves two possibilities. One guide boards and the other meets the group at the museum, so you need **five seats**. If both guides board, you need six. If both meet the group there, four seats are enough.

Try the same trip before and after the operator answers.

```sh
node ai/tour.mjs pair open
node ai/tour.mjs pair yes
node ai/tour.mjs pair one
```

The first two print `["How many of the two guides ride on the bus?"]`. In `yes`, the operator knows at least one guide rides. In `one`, the operator knows exactly how many. That command prints `[]`. Try `onsite`, `both` or `deferred` in place of `one` for the other quiet cases. Each command selects a local example. It saves no answers and leaves the [three website examples](../spec/website/tour.blastospec) unchanged. In those examples every guide listed rides.

### The ride back

**How many of the two guides ride the bus on the way back?** Four guests travel to the museum with one guide. The second guide meets them there. They need **five seats** on the way out. If both guides ride home with them, they need **six seats** on the way back.

Give the outward answer first and the return answer second.

```sh
node ai/tour.mjs round one open
node ai/tour.mjs round one yes
node ai/tour.mjs round one both
node ai/tour.mjs round one deferred
node ai/tour.mjs round open both
```

The first two commands ask only about the ride back. A “yes” still leaves the count open. The next two print `[]` because the operator answered or chose to wait. The last asks **How many of the two guides ride the bus on the way out?** Use `onsite` when neither guide rides that leg.

### Choose which ride to discuss first

If both counts are open, you can start with the ride home.

```sh
node ai/tour.mjs round open open
node ai/tour.mjs round open open --first return
node ai/tour.mjs round open deferred --first return
node ai/tour.mjs round deferred deferred --first return
```

The first command asks about the way out. That’s the default, also available as `--first outward`. The second asks about the way back. The third leaves the return decision for later and asks about the way out. The last prints `[]`.

Always give the outward choice first and the return choice second. `--first` breaks a tie between two questions. If only one suggestion is useful, you get that question.

### Stay with one ride

You have the list for the ride home and want to leave the morning pickup for later. Use `--only return` to ask about the ride home or wait.

```sh
node ai/tour.mjs round open yes --only return
node ai/tour.mjs round open deferred --only return
node ai/tour.mjs round open deferred --only outward
```

The first command asks how many guides ride back. The second prints `[]` and leaves both counts open. The third asks about the morning pickup. You can also try `onsite` instead of `deferred`. Then the operator has confirmed that neither guide rides home. That tells us nothing about the morning pickup.

Use one option per run. No option saves a decision. Both replies must be valid, even when you choose just one ride. A missing or invalid reply stops the command with an error and no question list.

### Pause both questions

The driver calls during a safety briefing. You want to wait on both counts. Later, you can check the ride home while the morning list is still missing.

```sh
node ai/tour.mjs round deferred deferred
node ai/tour.mjs round deferred open
node ai/tour.mjs round deferred onsite
node ai/tour.mjs round yes onsite
```

1. Both questions can wait. You get `[]`.
2. You’re ready to discuss the ride home. You get `["How many of the two guides ride the bus on the way back?"]`.
3. Neither guide rides home. You get `[]` again. This time the return count is zero. The morning count is still unknown.
4. You learn at least one guide rides out. You get `["How many of the two guides ride the bus on the way out?"]`.

Each command stands alone. Give both choices every time, morning first. Keep any count you know. A pause saves no answer and never supplies a number to the booking app.

### Resume one ride with a reminder

You’re back at the desk. The morning list can wait. You want to check how many guides ride home, even if the saved suggestion missed that question. Use `--remind return` for this run.

```sh
node ai/tour.mjs round deferred open --only return
node ai/tour.mjs round deferred open --remind return
node ai/tour.mjs round deferred onsite --remind return
```

With the [saved replies](tour-round-replies.json), the first two commands both ask **How many of the two guides ride the bus on the way back?** The third prints `[]` because the operator has confirmed that neither guide rides home.

In a temporary copy, change just the return reply’s `field` from `assignedGuides` to `none` or `paidTickets`. Run the commands again. Now the first waits and prints `[]`. The second still asks about the ride home. The third stays quiet.

Use `--remind outward` for the morning pickup. Only `open` and `yes` can produce a question. The reminder leaves the other ride alone, respects a pause and never fills in a count. Both replies must pass validation first. The reminder uses fixed wording on your computer. No model runs.

### What would a model see?

Run `node ai/tour.mjs --prompt` or `node ai/tour.mjs pair --prompt`. Each prompt describes a trip and shows two bookings. The first uses 236 UTF-8 bytes and the second uses 252, including the final newline. The second keeps paid tickets at four and changes assigned guides from zero to two. Neither prompt includes how many guides ride, seat totals, owner decisions, code or tests.

The [first handwritten reply](tour-reply.json) selects `guides` and the [second](tour-pair-reply.json) selects `assignedGuides`. The [reviewer](tour.mjs) checks the trip and revision before it asks about a group missing from the earlier booking. It supplies the wording locally. It skips `paidTickets`, which both bookings include, and `none`. No model runs. The [saved AI repair](../docs/CHANGE_REVIEW.md) tests a separate code suggestion on a copy.

Run `node ai/tour.mjs round --prompt outward` and `node ai/tour.mjs round --prompt return`. Each adds only the direction to the two-guide prompt. They use 266 and 265 UTF-8 bytes including the final newline, or 531 bytes for both. The reviewer checks [both saved suggestions](tour-round-replies.json) before it shows a question. Swapping the two replies or adding an answer, preferred order or reminder to either one stops the review. The prompt commands reject `--first`, `--only` and `--remind`.

Run `node ai/test-tour.mjs` to compare following each suggested field with reviewing it first. The first two exercises use eight and ten handwritten trials. Ten more round trips each count once in each direction. A wrong topic means the owner wanted a different question. An interruption means the owner wanted silence for that leg.

| Trip and approach | Wanted question | Correct silence | Missed question | Wrong topic | Interruption |
| --- | --- | --- | --- | --- | --- |
| One guide, suggested field | 1 | 0 | 1 | 1 | 5 |
| One guide, after review | 1 | 4 | 2 | 0 | 1 |
| Two guides, suggested field | 2 | 1 | 1 | 1 | 5 |
| Two guides, after review | 2 | 5 | 2 | 0 | 1 |
| Outward, suggested field | 2 | 1 | 1 | 1 | 5 |
| Outward, after review | 2 | 5 | 2 | 0 | 1 |
| Return, suggested field | 2 | 1 | 1 | 1 | 5 |
| Return, after review | 1 | 6 | 3 | 0 | 0 |

Each set missed a question when the reply chose paid tickets and another when it stayed silent. On the round trips, two operators had the same open choices and wanted [different questions first](QUESTIONS.md#tour). Asking about the outward trip helped one. For the other it counted as an interruption on the way out and a missed question on the way back. These trials check a fixed rule. They do not measure model quality or real owners’ preferences.

### Does the order help?

The [same test](test-tour.mjs) runs 16 new synthetic trips twice with identical states and replies. Only the second run uses the local choice. A separate label says which question the operator wants now, if any. The label never enters the review. For example, three trials start with the same request to discuss the return first. One operator wants that question now, one wants the outward question and one wants silence.

| Order | Wanted question | Correct silence | Missed question | Wrong direction | Interruption |
| --- | --- | --- | --- | --- | --- |
| Outward first | 6 | 2 | 2 | 4 | 2 |
| Local choice | 7 | 2 | 2 | 3 | 2 |

Here each trip counts once. Four questions changed direction. Two matched what the operator wanted, one stopped matching and one still interrupted. Both orders missed a question after a silent reply and another after a suggestion about paid tickets.

Scoring each direction separately, the local choice raised wanted return questions from two to four and lowered wanted outward questions from four to three. Return interruptions rose from one to three. Outward interruptions fell from five to two. A wrong direction counts as an interruption on one leg and a miss on the other. These examples check the rule with saved suggestions. No model ran in the test.

### Ask about the other ride or wait?

In one test, the operator wants to check the ride home but the suggestion mentions only paid tickets. The morning count is open and its suggestion points to guides. Here `--first return` switches to the morning pickup and `--only return` waits.

Run `node ai/test-tour.mjs` to compare these choices on 16 new synthetic trips. A separate author supplied the suggestions and labeled what each operator wanted. The reviewer sees the same states and replies twice. The labels stay in the test.

| Choice | Wanted question | Correct silence | Missed question | Wrong direction | Interruption |
| --- | --- | --- | --- | --- | --- |
| Ask about the other ride if needed | 11 | 1 | 0 | 0 | 4 |
| Stay with one ride | 4 | 4 | 7 | 0 | 1 |

Ten trips changed. Switching rides helped five times and interrupted once when the preferred ride was settled or deferred. When it was still open but the reply picked `paidTickets` or `none`, switching helped twice and interrupted twice.

Four separate follow-ups tested open rides with weak suggestions. Switching gave one wanted question, one wrong direction, one interruption and one miss. Waiting gave one correct silence and three misses. Two operators wanted different outcomes from the same inputs as earlier trials. In one case both choices missed a wanted return question because the reply said `none` and the outward count was settled.

### What changes when both questions wait?

Run `node ai/test-tour.mjs` to compare 16 synthetic trips from a separate author. Each operator has put one ride on hold. We tried leaving the other ride as given, then pausing any remaining open question. Both reviews use the same saved suggestions. Only the test knows what each operator wants.

| Choice | Wanted question | Correct silence | Missed question | Wrong direction | Interruption |
| --- | --- | --- | --- | --- | --- |
| Defer one ride | 5 | 6 | 2 | 0 | 3 |
| Pause both questions | 0 | 9 | 7 | 0 | 0 |

Pausing both avoided three interruptions and lost five wanted questions. Both choices missed two more. One reply pointed to paid tickets and another said `none`. In four trips the other count was already settled or on hold, so both choices stayed quiet.

Two dispatchers saw the same booking. One was ready to count riders going home. The other had to step away. The booking alone can’t settle [which questions should wait](QUESTIONS.md#tour). These trials measure a local rule on handwritten examples. No model ran.

### When does a reminder help?

Run `node ai/test-tour.mjs` to try 16 new synthetic trips from a separate author. Each trip runs twice, with and without a reminder. One ride stays on hold throughout. The reviewer sees the chosen ride, both states and both saved suggestions. Only the test sees the operator’s preference.

| Choice | Wanted question | Correct silence | Missed question | Wrong direction | Interruption |
| --- | --- | --- | --- | --- | --- |
| Wait if the reply misses the guides (`--only`) | 5 | 5 | 3 | 0 | 3 |
| Ask if the count is open (`--remind`) | 8 | 4 | 0 | 0 | 4 |

Four trips changed. After a silent reply, both reminders helped. After a suggestion about paid tickets, one helped and one interrupted an operator checking a lost bag. Both choices stayed quiet for all four settled counts. These synthetic examples leave the [operator’s choice](QUESTIONS.md#tour) open. The default stays the same.

### Ask again on the next visit?

Two dispatchers have already seen the question about the morning ride. One comes back to print the bus list and wants a reminder. The other just needs to correct a name and would rather wait. The booking and suggestion look the same.

Run `node ai/test-tour.mjs` to compare three choices on the original 16 synthetic trips from a separate author. On the first visit the count is open and the dispatcher sees one reminder. On the second visit we can stay quiet, ask again if the count is still open or ask only if we just learned that at least one guide rides (`open` to `yes`). The other ride stays on hold. Both visits use the same saved suggestions. Only the test remembers the first question and sees the preference.

| Second visit | Wanted question | Correct silence | Missed question | Wrong direction | Interruption |
| --- | --- | --- | --- | --- | --- |
| Still open, ask once | 0 | 4 | 4 | 0 | 0 |
| Still open, ask again | 4 | 0 | 0 | 0 | 4 |
| Still open, ask only after a first confirmation | 2 | 2 | 2 | 0 | 2 |
| Paused or settled, all three choices | 0 | 5 | 3 | 0 | 0 |

Of the eight open counts, four stayed at `open` and four changed to `yes`. In each group, asking again helped twice and interrupted twice. All three choices stayed quiet on the other eight visits. Two dispatchers wanted to revisit a pause and one wanted to double-check a recorded seat. Those three preferences count as misses, but only the operator can reopen a decision.

The command saves no history. Run `node ai/tour.mjs round deferred open --remind return` twice. Each run asks how many guides ride home. Change `open` to `one` or `deferred` for `[]`. These examples leave [when to ask again](QUESTIONS.md#tour) up to the operator. No model ran.

### Ask again after a guide confirms?

A guide confirms a seat on the way back. The dispatcher now knows that at least one guide rides home. Is this a good time to ask whether both ride?

The [offline test](test-tour.mjs) scores 20 fresh synthetic visits from a separate author. No visit repeats the same ride, first state, second state and suggested field from the original 16. On 12 visits the count is still open. Four stay at `open`, four stay at `yes` and four change from `open` to `yes`. The other ride stays on hold. Only the test remembers the first visit. The command still treats each run separately.

| Second visit | Wanted question | Correct silence | Missed question | Wrong direction | Interruption |
| --- | --- | --- | --- | --- | --- |
| Ask once, on the first visit | 0 | 6 | 6 | 0 | 0 |
| Ask every time the count is open | 6 | 0 | 0 | 0 | 6 |
| Ask again only after a first confirmation | 2 | 4 | 4 | 0 | 2 |
| Eight more visits after a pause or decision, all three choices | 0 | 8 | 0 | 0 | 0 |

Waiting for a first confirmation avoided four interruptions and missed four wanted reminders compared with asking every time. Each pair of open cases has the same facts and opposite preferences. These examples can’t tell us [which timing operators prefer](QUESTIONS.md#tour). The default stays the same. No model ran.

### Ask again after a guide withdraws?

A guide said yes to the ride home. Now the guide is unsure. Nobody else has confirmed. The count goes back to `open`. Use `onsite` only if both guides confirm they’ll meet the group there and need **zero** seats on that ride.

Try the three visits with the morning ride on hold.

```sh
node ai/tour.mjs round deferred open --remind return
node ai/tour.mjs round deferred yes --remind return
node ai/tour.mjs round deferred open --remind return
```

Each command asks **How many of the two guides ride the bus on the way back?** Change the last `open` to `onsite` for `[]`. The command saves no history.

Run `node ai/test-tour.mjs` to compare two ways to time a reminder. Only the test remembers earlier visits. It compares the second visit with the third, even if the count returns to its starting state. A separate author supplied 20 synthetic trips. Two dispatchers were undecided about a reminder after a withdrawal, so we scored 18.

| Third visit | Wanted question | Correct silence | Missed question | Wrong direction | Interruption |
| --- | --- | --- | --- | --- | --- |
| Ask only on a new confirmation (`open` to `yes`) | 3 | 12 | 2 | 0 | 1 |
| Also ask after a withdrawal (`yes` to `open`) | 5 | 10 | 0 | 0 | 3 |

Of the four dispatchers who expressed a preference after a withdrawal, two wanted the question and two wanted to wait. Both rules stayed quiet on four unchanged counts and six paused or settled rides, including two confirmed zeros. The other ride stayed on hold. These examples leave [the choice](QUESTIONS.md#tour) with the operator. The default stays the same. No model ran.

### Ask again when the suggestion changes?

You’ve already seen a reminder about the ride home. The saved reply was silent or mentioned paid tickets. Now it points to guides, but you still have the same bus list. Would another reminder help?

Run `node ai/test-tour.mjs` to compare two choices on 20 new synthetic trips from a separate author. Both start with a reminder and leave the other ride on hold. One asks again only when a guide confirms or withdraws (`open` to `yes` or back). The other also asks if the suggestion switches to `assignedGuides` while the count stays open.

On eight trips only the suggestion changed to guides. Four dispatchers wanted another question, three wanted quiet and one was undecided. The table includes those trips and 12 others. We left out two undecided preferences across the whole set.

| Second visit | Wanted question | Correct silence | Missed question | Wrong direction | Interruption |
| --- | --- | --- | --- | --- | --- |
| Wait for a confirmation or withdrawal | 3 | 9 | 5 | 0 | 1 |
| Also ask when the suggestion changes to guides | 7 | 6 | 1 | 0 | 4 |

Both choices missed a reminder when the return suggestion changed from guides to silence. Both stayed quiet after a pause or a decision, including a confirmed zero. Only the test remembers the first visit and sees the preferences. No model ran. The default stays the same and [the operator decides when to ask](QUESTIONS.md#tour).

The test rejects 28 invalid reply samples separately, including attempts to supply visit history or a preference. An error never earns credit for silence.

### Ask again when the guide suggestion returns?

You’ve seen the question about how many guides ride home. On your next visit the saved reply is silent. On the third visit it points to guides again. Nobody has changed their plans. **On four synthetic trips like this, two dispatchers wanted the reminder and two wanted quiet.**

Run `node ai/test-tour.mjs`. Both choices ask on the first visit, stay quiet on the second and leave the other ride paused. On the third visit, one stays quiet and the other asks if the suggestion returns to guides. The count stays `open` or `yes` throughout each trip.

A separate author supplied 12 trips. Alongside the four above, four replies returned to guides after mentioning paid tickets and four never returned to guides. On the third visit, two replies wrongly suggested paid tickets. Neither choice asked about tickets. We scored only the ten third visits with a stated preference.

| Third visit | Wanted question | Correct silence | Missed question | Wrong direction | Interruption |
| --- | --- | --- | --- | --- | --- |
| Ask just once | 0 | 5 | 5 | 0 | 0 |
| Repeat when the suggestion returns to guides | 4 | 2 | 1 | 0 | 3 |

Both choices missed a wanted reminder when the reply stayed silent twice. Only the test remembers visits and sees the preferences. The [prompts](#what-would-a-model-see) stayed at 266 UTF-8 bytes outward and 265 on return. No model ran. The default stays the same and [the operator decides](QUESTIONS.md#tour).

## Review an app’s services

**Alder & Ember wants guests to see tonight’s menu on its website and mobile apps.** In this [Blasto Vibe exercise](../PLAN.md#blasto-vibe), the fictional upscale steakhouse uses a hosting service to preview the menu and serve the site. A build service is a suggestion for building the mobile apps.

**Does this app already have a Build service account it can use for builds?** Switch to the shop and the question goes away. Its sample already lists a build service.

Try the offline review from the repository root with Node 24. These commands print a local summary. They never connect to a service.

```sh
node ai/vibe.mjs steakhouse
node ai/vibe.mjs steakhouse develop
node ai/vibe.mjs steakhouse build
node ai/vibe.mjs steakhouse@2 build
node ai/vibe.mjs steakhouse@3 build
node ai/vibe.mjs steakhouse@4 build
node ai/vibe.mjs steakhouse deploy
node ai/vibe.mjs shop build
```

Leave off the stage to see one app’s whole list. Choose a stage to see only the relevant task, service, connection status and secret reference. A reference here is a display label with a scope.

| App | Stage | Task | Service | Reference and scope |
| --- | --- | --- | --- | --- |
| Alder & Ember | develop | Menu preview | Hosting service connected | Menu preview (group) |
| Alder & Ember | build | Mobile build | Build service recommended | None |
| Alder & Ember | deploy | Restaurant site | Hosting service connected | Dining site (app) |
| Shop | develop | Catalog | Shop hosting service connected | Catalog archive (account) |
| Shop | build | Mobile build | Build service connected | Shop build (app) |
| Shop | deploy | Shop page | Shop hosting service connected | Shop site (app) |

**What if the same restaurant tries another build service?** `steakhouse@2` selects a [second sample](vibe-steakhouse-2.json) for Alder & Ember. The question changes to **Does this app already have a Backup build service account it can use for builds?** The menu preview and site stay the same. Both build services are suggestions. Run `node ai/vibe.mjs steakhouse build` again to see the original.

**What if the restaurant connects the backup build service?** In the [third sample](vibe-steakhouse-3.json), `steakhouse@3 build` shows it as connected with the app label **Restaurant build**. The account question disappears, even though the [saved suggestions](vibe-steakhouse-3-replies.json) mention both an account and build timing. The [owner still decides](QUESTIONS.md#restaurant) whether to discuss timing and whether to approve any build.

**What if the connection is lost?** In the [fourth sample](vibe-steakhouse-4.json), `steakhouse@4 build` shows the backup build service as **disconnected**. The old build label disappears. The [saved replies](vibe-steakhouse-4-replies.json) suggest asking about an account twice. The review stays quiet. Only the owner can decide whether to reconnect, use another service or sign up.

The [steakhouse](vibe-steakhouse.json) and [shop](vibe-shop.json) each list their own connections and scopes. The [reviewer](vibe.mjs) checks every stage against the fixed samples and supplies the labels. A group or account label never carries over to another stage or app. A missing or conflicting assignment on a connected stage stops the review with no output. The exercise stores no secret values, grants no access, signs up for nothing and runs no builds or deployments.

**What would AI see?** Only a build review prepares a prompt. The only detail that varies is the connection status. The first two restaurant samples produce the same 184-byte prompt. Once connected, the restaurant and the shop have identical 182-byte prompts. After disconnection the restaurant prompt takes 185 bytes. These counts include the final newline in UTF-8. App and service names, revisions, labels and scopes stay local. No model runs.

Each handwritten reply suggests just a topic. The [original restaurant replies](vibe-steakhouse-replies.json), [second set](vibe-steakhouse-2-replies.json), [third set](vibe-steakhouse-3-replies.json), [fourth set](vibe-steakhouse-4-replies.json) and [shop replies](vibe-shop-replies.json) each have a local header. Both the inventory and the reply header must match the selected app, revision, `buildService` and `buildStatus`. The second and fourth samples have the same connections and references. The status keeps an old recommendation from passing as a lost connection even if someone changes the revision number. A matching header cannot prove when a reply was written.

Run `node ai/test-vibe.mjs` to score four sets of hypothetical preferences. Each experiment reuses the same six trials as the row above it.

| Six trials per set | Wanted questions shown | Correct silences | Missed questions | Unwanted questions |
| --- | --- | --- | --- | --- |
| Original restaurant and shop | 2 | 2 | Account, after a silent reply | Account, when timing mattered more |
| Restaurant after the switch | 2 | 2 | Timing, even with a timing suggestion | Account, when the owner wanted silence |
| Backup build service connected | 0 | 3 | Timing three times | None |
| Timing experiment | 2 | 2 | Timing after an account suggestion | Timing when the owner wanted silence |
| Backup build service disconnected | 0 | 3 | Account twice and timing once | None |
| Account experiment | 1 | 1 | Account after a silent reply | Account twice when the owner wanted silence and once when timing mattered more |

The command stays quiet after connection or disconnection. Only the test tries asking about timing when connected. For the last row, it replays the same topics with the backup build service marked as recommended. Asking about an account helped one owner and interrupted three. These trials measure local review of handwritten suggestions. No model ran.

## Rebuild and test a seat counter

One arrival leaves four seats. A counter that waits for a pair before subtracting two seats would still show five. It passes both [saved examples](../spec/room.blastospec) because both guest counts are even. Try testing every possible count.

From a trusted checkout with Node 24, Rust 1.88 and the WASI target installed, run the offline exercise.

```sh
cargo build --release --locked
node ai/check-regeneration.mjs
```

The [exercise](check-regeneration.mjs) asks `blasto spec check --plan` for the class limits. A small builder gets just the interface and a [sample rule](room-build.json) that each guest takes one seat. It creates a new Blasto program in a temporary folder without reading the original code or the answers. No model or network call is needed for the exercise.

| Program | Two examples in Spec | Extra checks for the sample rule |
| --- | --- | --- |
| Rebuilt counter | Both pass | All six counts pass |
| Deliberately broken pair counter | Both pass | Fails at one, three and five guests |

The exercise measures both programs on native and WASI builds, checks the two reports per program with the native Spec checker and rejects six guests. A separate table checks the one-seat-per-person rule, including zero seats left after five arrivals. Those checks leave the saved examples unchanged. They can’t tell us [what the teacher wants at five arrivals](QUESTIONS.md).

This builder understands one rule for one class. The rule file is separate from the Spec format. The checker itself never generates or runs code. [See the plan for rebuilding larger features.](../PLAN.md#rebuild-and-test-from-spec)

## Try the offline review

Run from the repository root with Node 24. This source preview uses a [handwritten reply](room-reply.json). It makes no model requests, runs no app code and writes no files.

```sh
node ai/propose.mjs ai/room-context.json --review ai/room-review.json ai/room-reply.json
```

Expect one draft. The saved reply suggests five guests. The assistant supplies the question **What should the app show when all five seats are taken?** The draft contains no answer.

To decide later, copy [the local review file](room-review.json) to a new file, change `"deferred": []` to `"deferred": [{"guests": 5}]` and run the command with the copy in place of `ai/room-review.json`. Expect `[]`. Remove the entry to reconsider it. Deferring a question changes no rules.

For [a shop](../examples/web.blasto), try a second operation.

```sh
node ai/propose.mjs ai/context.json --review ai/review.json ai/reply.json
```

Expect **What should a 500-cent order cost with 100% off?** The person responsible for pricing decides. Try a different suggestion or a catalog item the owner already covered.

```sh
node ai/propose.mjs ai/context.json --review ai/review.json ai/rounding-reply.json
node ai/propose.mjs ai/catalog-context.json --review ai/catalog-review.json ai/catalog-reply.json
```

The shop asks how to round half a cent on a 101-cent order. The catalog returns `[]`. All three item IDs are covered, even the one with no known price. A failed lookup is still an [open question](QUESTIONS.md).

### Pause one price or both?

You’ve put off deciding what a 500-cent order should cost with 100% off. Should the shop ask again for 501 cents? **You choose which prices can wait.**

Copy [the saved reply](reply.json) and [the local review](review.json) into a fresh folder.

```sh
folder=$(mktemp -d) || exit 1
cp ai/reply.json ai/review.json "$folder/" || exit 1
echo "$folder"
```

In the reply copy, change `scenario` to `"second"` and `cents` inside `inputs` to `501`. In the review copy, set `deferred` to `[{"cents":500,"pct":100}]`.

```sh
node ai/propose.mjs ai/context.json --review "$folder/review.json" ai/reply.json "$folder/reply.json"
```

Expect **What should a 501-cent order cost with 100% off?** To pause both, set `deferred` to `[{"cents":500,"pct":100},{"cents":501,"pct":100}]` in the copy. Run the same command for `[]`. Add `ai/rounding-reply.json` at the end and the shop can still ask about rounding.

Each entry pauses one exact price and discount. To pause every full discount in a batch, list each distinct open pair with `pct` set to `100`. The [local list](#how-the-assistant-chooses) holds up to 64 pairs. A new price can still prompt a question. Remove an entry to reconsider it. Neither choice settles the [pricing rule](QUESTIONS.md#shop).

### Reopen one of three prices

Start with both full discounts [paused](#pause-one-price-or-both). In the same folder, make another copy of `ai/reply.json` called `third.json`. Set `scenario` to `"third"` and `cents` inside `inputs` to `502`.

```sh
node ai/propose.mjs ai/context.json --review "$folder/review.json" ai/reply.json "$folder/reply.json" "$folder/third.json"
```

Expect **What should a 502-cent order cost with 100% off?** Add `{"cents":502,"pct":100}` to `deferred` in the review copy and run again for `[]`. Remove only the entry for 501 cents. The same command now asks about 501 cents. [Compare both choices](#ask-at-a-third-price-or-wait) before deciding when you want a reminder.

### What if the reply for 501 cents is missing?

Keep [501 cents open](#reopen-one-of-three-prices) and leave its reply out of the command. The shop can still ask **How should the shop round half a cent when a 101-cent order is 50% off?**

```sh
node ai/propose.mjs ai/context.json --review "$folder/review.json" ai/reply.json "$folder/third.json" ai/rounding-reply.json
```

To wait, add `{"cents":101,"pct":50}` to `deferred` in the review copy and run again for `[]`. Copy `"$folder/reply.json"` to `"$folder/restored.json"`, change its `scenario` to `"restored"` and append `"$folder/restored.json"` to the command. The 501-cent question returns whether you paused rounding or left it open.

The shop reviews only the replies you list. If you name a file it can’t read, the review stops with exit 1 and no question list.

### Which reopened price comes first?

Reopen 500 and 501 cents together. In the [three-price example](#reopen-one-of-three-prices), set `deferred` in the review copy to `[{"cents":502,"pct":100}]`.

```sh
node ai/propose.mjs ai/context.json --review "$folder/review.json" ai/reply.json "$folder/reply.json" "$folder/third.json"
```

Expect **What should a 500-cent order cost with 100% off?** Both full discounts have equal priority. The scenario ID `full` comes before `second`.

In `"$folder/reply.json"`, change only `scenario` from `"second"` to `"early"`. Run again. Now the shop asks about **501 cents** because `early` comes before `full`. Reversing the reply files gives the same question. To discuss 500 cents first, add `{"cents":501,"pct":100}` back to `deferred`. The [comparison](#does-renaming-a-reply-help) shows why the ID alone can’t tell us what the owner wants.

## Inspect an existing app

**Check the counts first.** In a [combined checkout](../docs/handoffs/README.md#check-all-three-together), choose a trusted specification, a target and a saved report for the same revision. Use synthetic or authorized, sanitized data only.

```sh
node ai/inspect.mjs spec/room.blastospec --target python spec/room-results-v2.json --review ai/room-review.json ai/room-reply.json
```

The two observations match. The report shows five seats at the start and three after two arrivals. The only question is about five arrivals. Try the following changes on separate copies.

| Change | What to expect |
| --- | --- |
| Set the second result’s `actual` to 4 | The explanation shows 3 expected and 4 reported. The question waits. Exit 4. |
| Change the second result’s `guests` to 3 or remove a covered ID | The files no longer describe the same cases. No output. Exit 1. |
| Put `{"guests":5}` in the review file’s `deferred` list | Both observations still match. The question stays hidden. Exit 0. |

**Try the discount next.** Python needs only the calls and limits. The assistant checks the report locally with Spec, then checks that the review file covers exactly the same IDs and inputs. The question selector receives no measurements or answers.

```sh
work=$(mktemp -d)
node spec/check.mjs spec/shop.blastospec --plan > "$work/plan.json" &&
python3 -I spec/measure.py < "$work/plan.json" > "$work/shop.blastospec" &&
node ai/inspect.mjs spec/shop.blastospec --target python "$work/shop.blastospec" --review ai/review.json ai/rounding-reply.json
```

Both saved examples pass. The price of a 101-cent order with 50% off remains open. The [sample addition](shop-addition.json) uses 100 cents with the same discount. Its result divides evenly. It cannot settle how the shop should round.

Keep the entire output local. It includes the owner’s expected numbers. A report describes only the cases that ran. Neither a saved result nor a question can become a rule on its own.

## Draft a specification from decisions

The teacher supplies two numbers. Start with five seats. After two arrivals, show three seats left. Turn [those decisions](room-decisions.json) into a draft with one sentence and one checkable example per decision.

```sh
node ai/define.mjs ai/room-context.json ai/room-decisions.json
```

The command prints a revision 1 specification with just those two examples. It adds no case for five arrivals. Supply a separate, owner-authored file with the same operation and version, `baseRevision` zero for a new draft and a list of `decisions`. Use `id`, `guests` and `seatsLeft` for the class or `id`, `cents`, `pct` and `totalCents` for the discount. The catalog supports reviewing questions and explaining measurements. It has no decision template.

To try adding [one arrival](room-addition.json), use a [combined checkout](../docs/handoffs/README.md#check-all-three-together) with the trusted Spec checker. Keep the context and `baseRevision` at the current revision. Use a fresh directory for the candidate.

```sh
work=$(mktemp -d)
node ai/define.mjs ai/room-context.json ai/room-addition.json --extend spec/room.blastospec > "$work/candidate.json" &&
node spec/check.mjs "$work/candidate.json" --against spec/room.blastospec --plan
```

Expect `review-needed` and exit 3. The candidate keeps the original examples, adds one guest and increments the revision. The command checks temporary copies with Spec before printing. A different purpose, bounds or revision, repeated inputs or IDs, or more than 64 examples stops the draft. Baselines and formatted drafts can be up to 64 KiB. Contexts and decision files can be up to 8 KiB each.

To rehearse the shop addition, run `node ai/define.mjs ai/context.json ai/shop-addition.json --extend spec/shop.blastospec`. Expect a separate revision 2 with a 50-cent total. The [shop exercise](check-shop.mjs) measures the draft with Python and simulates a 51-cent result in a copy. The one-cent overcharge must fail. Even a match against the candidate still needs review against the original.

Keep decisions outside prompts. Reports, model replies and approvals fail the format check. Anyone can type a number into a file. Verify who supplied the decisions and which baseline they reviewed. This command cannot approve a change or update the app.

## Explain what the app did

After two arrivals, did the counter show the three seats the teacher expected? Use a [combined checkout](../docs/handoffs/README.md#check-all-three-together) with Spec. Start with a saved Python report.

```sh
node ai/explain.mjs spec/room.blastospec --target python spec/room-results-v2.json
```

Expect two matches. Each line gives the inputs, the rule and the reported value. To check a proposed change, add the second report as the last argument. Use the same trusted specification and target for both. Keep the checker, runner and decisions outside the edit. Run `node ai/check-workstreams.mjs` to see this comparison on native and WASI. A temporary calculation takes away only one seat for every two people. The original takes away one seat per person.

```text
After 2 arrivals, the rule calls for 3 seats left. First report showed 4 seats left. Second report showed 3 seats left. Now matches.
```

The command uses fixed wording and checks both reports with Spec before showing either. It reads version 2 measurements for the class and discount, and version 3 for the catalog. Choose `python`, `blasto-native`, `blasto-wasi`, `blasto-worker` or `blasto-browser` independently. A stale input or wrong target stops the comparison with exit 1. Exit 4 means the last report has a mismatch. Exit 0 means it matched the saved examples.

Keep the explanation local. It contains decisions and observations. A report cannot prove which code ran, when it ran or whether anyone approved the change. Unmeasured cases stay open.

For a [catalog migration](https://github.com/blastoinc/blasto/blob/bb333bf8f6b07a632aebc7692d925f05a7e6dd86/spec/README.md#check-a-migration), `sqlite` also works for revision 1. Spec uses synthetic price history in memory. AI explains one target at a time. Use Spec’s `--compare` for two different targets. It flags either program giving a wrong answer, even when both make the same mistake.

### Check two sets of carts and greetings

The first cart charged for free items. The second greeting failed on a normal visit. Was that visit working before? A mix-up in the first report means we can’t tell yet.

Try this source preview offline with Node 24 and a [local release build](../docs/handoffs/README.md#check-all-three-together). Make two copies of the [sample reports](../spec/website/).

```sh
first=$(mktemp -d)
second=$(mktemp -d)
cp spec/website/cart-results.json spec/website/greeting-results.json "$first/"
cp spec/website/cart-results.json spec/website/greeting-results.json "$second/"
```

Edit only the copies.

| Folder | File | Change |
| --- | --- | --- |
| First | `cart-results.json` | Set `actual` for `free` to 1. |
| First | `greeting-results.json` | Set `actual` for `override` to 200. Swap the request numbers by setting `inputs.request` to 4 for `post` and 3 for `head`. |
| Second | `greeting-results.json` | Set `actual` for `visit` to 503. |

```sh
node ai/explain.mjs --check-website "$first" "$second"
```

```text
First · Browser cart · Failed (free) · The cart charged for free items.
First · Worker greeting · Skipped (visit, override, post, head) · Check the report and request numbers.
Second · Browser cart · All four totals match.
Second · Worker greeting · Failed (visit) · A normal visit should return HTTP 200.
```

Both POST and HEAD still say 405. The [swapped requests](../spec/README.md#what-if-post-and-head-trade-places) make all four first greetings unreliable, even `override` (exit 1). Restore just those numbers to 3 for `post` and 4 for `head`. Run the command again. The second line changes to

```text
First · Worker greeting · Failed (override) · A request to set the hour should return HTTP 400.
```

Now `free`, `override` and `visit` all fail (exit 4). Restore the original files in the first folder and only the second `visit` fails (exit 4). Restore the second greeting too and all 16 examples match (exit 0).

The labels follow the folder order. Only the browser cart and Worker greeting count. Both [Spec checkers](../spec/README.md#replay-reports-across-all-five-website-rules) must agree on each folder. A missing or invalid report skips just its four examples. The summary doesn’t give the cause. Keep trusted folders and separate regular files unchanged during the check. The explanation omits paths, inputs and reported values. It runs no model, cannot prove which app ran and leaves video playback open for review.

### Did the second cart stop charging for free items?

Yes. Both cart reports were complete, so we can see the correction. We can also see a failed visit in the second greeting. The first greeting was skipped, so we can’t tell whether that failure is new.

Use the [two sample folders](#check-two-sets-of-carts-and-greetings) with all three edits still in place. Run this offline source preview with Node 24 and a local release build.

```sh
node ai/explain.mjs --compare-website "$first" "$second"
```

```text
Browser cart · Corrected (free) · Only the first report failed. The cart charged for free items.
Worker greeting · First report invalid · Skipped (visit, override, post, head) · Check the report and request numbers.
Worker greeting · Second report · Failed (visit) · A normal visit should return HTTP 200.
```

Any missing or invalid report gives exit 1. In the first greeting, restore request 3 for `post` and 4 for `head`. Run the same command again. Now the greeting lines tell us what changed (exit 4).

```text
Worker greeting · New failure (visit) · A normal visit should return HTTP 200.
Worker greeting · Corrected (override) · Only the first report failed. A request to set the hour should return HTTP 400.
```

Restore the second greeting from the sample. All eight examples in the second folder now pass (exit 0). The first folder still has two failures. Use `--check-website` if either folder’s failures should give exit 4.

Folder order sets the direction. **Still failing** means the same example failed twice, even if the wrong answers differ. Only the browser cart and Worker greeting count. The comparison uses the same local checks and privacy rules as `--check-website`. It cannot prove which code ran or approve a change.

### Check all three restaurant rules

In the [sample reports](restaurant/), the native app showed Reserve too soon, allowed a test build before approval and missed the last table. The WASI reports are missing. Try this source preview offline with Node 24 and a [local release build](../docs/handoffs/README.md#check-all-three-together).

```sh
node ai/explain.mjs --check-restaurant ai/restaurant --target both
```

```text
Native · Reserve · Failed (unchecked) · The example showed Reserve before the owner verified the link.
WASI · Reserve · Skipped all four Reserve examples. Check the report and target.
The owner must verify that the link opens the right restaurant on OpenTable.
Native · Test build · Failed (pending) · The example allowed a test build before the owner approved it.
WASI · Test build · Skipped all four test build examples. Check the report and target.
Only the owner can approve a real build.
Native · Confirmations · Failed (two) · Neither request for the last table got a confirmation.
WASI · Confirmations · Skipped all three confirmation examples. Check the report and target.
The restaurant decides who gets the table.
```

A missing or invalid report skips just its examples (exit 1). Replace `both` with `blasto-native` to see the three failures alone (exit 4) or `blasto-wasi` to see the skips alone. When all selected examples match, the command exits 0.

For [fresh measurements](../spec/README.md#include-the-restaurant), use your own trusted folder in place of `ai/restaurant`. Leave it unchanged during the check. The explanation uses [one folder check](../spec/README.md#check-all-six-restaurant-reports-together) agreed by both Spec checkers. Cart and greeting results do not affect the restaurant’s exit code. The wording comes from this checkout and omits paths and raw values. No model runs. Reports cannot prove which app ran or settle any owner decision.

### Compare two restaurant folders

The second sample waits for the owner to check a new link. But it still shows **Reserve** after the link is removed. Did either request for the last table get a confirmation? The second folder has no confirmation report, so that question stays open.

Try the [first](restaurant/) and [second](restaurant-next/) synthetic folders with Node 24 and a [local release build](../docs/handoffs/README.md#check-all-three-together). Choose one target for both folders.

```sh
node ai/explain.mjs --compare-restaurant ai/restaurant ai/restaurant-next --target blasto-native
```

```text
Native · Reserve · New failure (removed) · The example showed Reserve after the link was removed.
Native · Reserve · Corrected (unchecked) · Only the first report failed. The example showed Reserve before the owner verified the link.
The owner must verify that the link opens the right restaurant on OpenTable.
Native · Test build · Corrected (pending) · Only the first report failed. The example allowed a test build before the owner approved it.
Only the owner can approve a real build.
Native · Confirmations · First report · Failed (two) · Neither request for the last table got a confirmation.
Native · Confirmations · Second report missing · Skipped all three confirmation examples. Check the report and target.
The restaurant decides who gets the table.
```

The missing report gives exit 1. A stale input or wrong target marks that report invalid and also gives exit 1. A result from the other folder stays visible on its own. Only two complete reports for the same rule can show a correction or a new failure.

In a copy of the second folder, add [the first confirmation report](restaurant/blasto-native.json) under its original name. Compare again. Both fail `two` and the second still fails `removed` (exit 4). In that copy, set `actual` to 1 for `two` and to 0 for `removed`. Now all eleven examples in the second folder match (exit 0).

For [your own measurements](../spec/README.md#include-the-restaurant), choose `blasto-native` or `blasto-wasi`. Keep two trusted folders with separate regular files unchanged during the check. Both [Spec checkers](../spec/README.md#check-all-six-restaurant-reports-together) must agree on each folder. The explanation omits paths and raw values. Cart and greeting results do not count. Folder order sets the direction of the comparison. Saved reports cannot establish when the app ran or who approved a change. No model runs.

### Did anyone get a confirmation?

Two parties ask for the last table at the same dinner time. The [draft rule](../spec/website/steakhouse.blastospec) calls for one confirmation in total. In this [synthetic report](restaurant/blasto-native.json), neither party got one. Try the source preview offline with Node 24 and a [local release build](../docs/handoffs/README.md#check-all-three-together).

```sh
node ai/explain.mjs --check-confirmations ai/restaurant --target blasto-native
```

```text
Failed (two) · Neither request for the last table got a confirmation.
The restaurant decides who gets the table.
```

The example named `two` failed (exit 4). In a copy of the folder, change its `actual` to 1 and check the copy. All three examples should match (exit 0). Change it to 2 and the entire confirmation report is invalid (exit 1). The rule allows at most one confirmation. A missing report gives the same message. Try the original folder with WASI.

```sh
node ai/explain.mjs --check-confirmations ai/restaurant --target blasto-wasi
```

```text
Table confirmations skipped. Check the report, target and local Blasto release build.
```

Both [Spec checkers](../spec/README.md#include-the-restaurant) must agree. Missing Reserve and test build reports leave this result visible. Keep the folder trusted and unchanged during the check. The explanation uses fixed wording and omits paths and raw values. This [counting example](../spec/README.md#include-the-restaurant) handles both requests together. It cannot prevent double booking across separate calls. No model runs and no table gets booked.

#### Check both confirmation reports

Neither request got a confirmation in the native example. The WASI report is missing. Check both at once to see the difference.

```sh
node ai/explain.mjs --check-confirmations ai/restaurant --target both
```

```text
Native · Failed (two) · Neither request for the last table got a confirmation.
WASI · Skipped all three confirmation examples. Check the report and target.
The restaurant decides who gets the table.
```

Try [the same mistake on both targets](../spec/README.md#did-both-versions-miss-the-last-table). In a fresh folder, save the [sample](restaurant/blasto-native.json) as `blasto-native.json` and `blasto-wasi.json`. In the second copy, set `target` to `blasto-wasi`. Run the command with the new folder. Both targets fail `two` (exit 4). Change `actual` for `two` to 1 in just one file. That target now matches and the other still fails (exit 4). Correct both and all six examples match (exit 0).

A missing file, stale request count, wrong target or two confirmations skips all three examples for that target (exit 1). The other result stays visible. Only the two confirmation reports count toward this command’s exit code, even when a test build fails.

### Did Reserve appear too soon?

The restaurant wants to hide **Reserve** until the owner verifies the OpenTable link. In the [sample report](restaurant/blasto-native-reserve.json), the app showed Reserve too soon. Try this source preview offline with Node 24 and a [local release build](../docs/handoffs/README.md#check-all-three-together).

```sh
node ai/explain.mjs --check-reserve ai/restaurant --target blasto-native
```

```text
Failed (unchecked) · The example showed Reserve before the owner verified the link.
The owner must verify that the link opens the right restaurant on OpenTable.
```

Here `unchecked` names the [example](../spec/website/growth-reserve.blastospec) for a new link. The check ran and failed (exit 4). In a copy of the folder, change only `actual` for `unchecked` to 0 and check that copy. All four Reserve examples should match (exit 0), even if the test build report is missing or fails.

The sample has no WASI report. Try the other target to see a skipped check (exit 1).

```sh
node ai/explain.mjs --check-reserve ai/restaurant --target blasto-wasi
```

```text
Reserve examples skipped. Check the report, target and local Blasto release build.
```

Both [Spec checkers](../spec/README.md#include-the-restaurant) must agree. A stale input anywhere in the Reserve report hides all four results. Keep the folder trusted and unchanged during the check. The explanation uses fixed wording and omits paths and input values. It runs no model, opens no links and cannot verify a real destination.

#### Check both Reserve reports

One version shows Reserve too soon. The other hides it even after the owner verifies the link. Try both mistakes with two copies of the [synthetic sample](restaurant/blasto-native-reserve.json).

1. In a fresh folder named `reserve-demo`, save the sample as `blasto-native-reserve.json` and `blasto-wasi-reserve.json`.
2. In the WASI copy only, set `target` to `blasto-wasi`. Set `actual` to 0 for both `unchecked` and `ready`. Leave the inputs alone.

```sh
node ai/explain.mjs --check-reserve reserve-demo --target both
```

```text
Native · Failed (unchecked) · The example showed Reserve before the owner verified the link.
WASI · Failed (ready) · The example hid Reserve despite a verified link.
The owner must verify that the link opens the right restaurant on OpenTable.
```

Both examples fail (exit 4). Change `actual` for `unchecked` to 0 in the native copy. Only WASI still fails (exit 4). Set `actual` for `ready` to 1 in the WASI copy and all eight examples match (exit 0).

Try the same command with `ai/restaurant` in place of `reserve-demo`. Native still fails `unchecked`. The missing WASI report skips all four WASI examples (exit 1). A stale input or wrong target also skips just that report. Build and confirmation failures leave the Reserve results and exit code unchanged.

### Did the test build wait for approval?

A restaurant wants its mobile app to wait for the owner’s approval before allowing a private test build. The [sample report](restaurant/blasto-native-build.json) deliberately breaks that [rule](../spec/website/growth-build.blastospec). Try this offline with Node 24 and a [local release build](../docs/handoffs/README.md#check-all-three-together).

```sh
node ai/explain.mjs --check-build ai/restaurant --target blasto-native
```

```text
Failed (pending) · The example allowed a test build before the owner approved it.
Only the owner can approve a real build.
```

That failure gives exit 4. Try the other target. The sample folder has no WASI report, so the test build stays **unchecked** (exit 1).

```sh
node ai/explain.mjs --check-build ai/restaurant --target blasto-wasi
```

```text
Restaurant test build unchecked. Check the report, target and local Blasto release build.
```

In a copy of the folder, change only the `actual` value for `pending` to 0. The native check should now match all four examples (exit 0). A stale input anywhere in the build report withholds all four results.

You can also use [saved website reports](../spec/README.md#include-the-restaurant). Keep the folder trusted and unchanged during the check. [Spec](../spec/README.md#include-the-restaurant) checks the folder with both checkers. This command explains only the selected test build, so a missing Reserve report leaves its result visible. The explanation omits paths and input values. It runs no model, starts no build and cannot verify a real approval.

#### Check both restaurant builds together

The native example allowed a test build too soon. The sample folder has no WASI build report. Check both at once to see which failed and which was skipped.

```sh
node ai/explain.mjs --check-build ai/restaurant --target both
```

```text
Native · Failed (pending) · The example allowed a test build before the owner approved it.
WASI · Skipped all four test build examples. Check the report and target.
Only the owner can approve a real build.
```

A missing or invalid build report skips all four examples for that target (exit 1). The other result stays visible. Both [Spec checkers](../spec/README.md#check-all-six-restaurant-reports-together) must agree. Only the two build reports count toward this command’s exit code.

In a fresh folder, save the [sample](restaurant/blasto-native-build.json) as `blasto-native-build.json` and `blasto-wasi-build.json`. In the second copy, set `target` to `blasto-wasi` and change `actual` for `pending` to 0. Run the same command with the new folder. WASI now matches and native still fails (exit 4). Correct `pending` in the native copy too and all eight examples match (exit 0). These synthetic reports cannot establish which code ran or grant approval.

### Which tour build missed a seat?

Both builds can miss the same guide. One can also get a second booking wrong. In a [combined checkout](../docs/handoffs/README.md#check-all-three-together) with a local release build, copy the two sample reports to a fresh folder.

```sh
work=$(mktemp -d)
cp spec/website/tour-blasto-*.blastospec "$work/"
node ai/explain.mjs --compare-tour "$work"
```

Expect `Native and WASI match all three tour examples.` and exit 0. In both copies, set `actual` to 3 for `one-guide`. In `tour-blasto-wasi.blastospec` only, set `actual` to 5 for `two-guides`. Run the command again.

```sh
node ai/explain.mjs --compare-tour "$work"
```

```text
One guide (one-guide) · Native and WASI show the same wrong seat count.
Two guides (two-guides) · Native matches. WASI fails.
```

Change the WASI result for `one-guide` to 2. The first line now says the two wrong counts differ. Both comparisons exit 4. [Spec](../spec/README.md#did-both-builds-miss-the-same-seat) checks each build against the [tour examples](../spec/website/tour.blastospec). The explanation uses both failure lists to tell which build needs attention.

Use separate regular files up to 64 KiB each in a trusted folder. A missing file, a wrong target or an invalid report stops the command with exit 1 and hides both results. A missing guide count stops the comparison even when zero guides would be correct. The explanation omits counts and paths. It runs locally without a model and cannot verify which code produced the reports.

### Which cart still charges for free items?

Two reports can agree on a wrong total. In a [combined checkout](../docs/handoffs/README.md#check-all-three-together) with a local release build, make two copies of the [sample cart report](../spec/website/cart-results.json).

```sh
first=$(mktemp -d)
second=$(mktemp -d)
cp spec/website/cart-results.json "$first/"
cp spec/website/cart-results.json "$second/"
```

In both copies of `cart-results.json`, set `actual` to 1 for `free`. Then run the local comparison.

```sh
node ai/explain.mjs --compare-cart "$first" "$second"
```

```text
Free items (free) · Both reports show the same wrong total.
```

Restore just the second copy and try again.

```sh
cp spec/website/cart-results.json "$second/"
node ai/explain.mjs --compare-cart "$first" "$second"
```

```text
Free items (free) · The first report fails. The second matches.
```

Both commands exit 4 because at least one report fails. Reverse the folders and the second report fails. Both target `blasto-browser`, so “first” and “second” follow the command order. A copy cannot prove which app ran.

[Spec](../spec/README.md#what-if-both-carts-charge-for-the-free-item) checks each report against the [cart examples](../spec/website/cart.blastospec). The explanation uses each list of failures even when `different` is empty. Exit 0 means both reports match every example. Use separate regular files up to 64 KiB each in trusted folders. If either report is missing or invalid, both paths name the same file or the checkers disagree, the command exits 1 without a comparison.

The explanation uses fixed wording and omits paths and totals. No prompt or model is involved. Run `node ai/test-explain.mjs` to try different mistakes in the two copies.

## Check each step

Tap **Check in one** twice, then **Undo**. You should see one guest and four seats left. Reset the class and the counter goes back to five seats. Checking only that last screen could hide a broken Undo.

Use the [ordered examples from Spec](https://github.com/blastoinc/blasto/blob/6629f39414a63e7aa0e9c21fd19e95231eef74c1/spec/README.md) in a combined checkout. Run these commands from the root.

```sh
work=$(mktemp -d)
node spec/check.mjs spec/class-flow.blastospec --plan > "$work/plan.json" &&
python3 -I spec/measure.py < "$work/plan.json" > "$work/report.json" &&
node ai/explain.mjs spec/class-flow.blastospec --target python "$work/report.json"
```

Expect eight matches across two sessions. Step zero shows the starting count for each session. Each later line names the action and shows what happened. Here is the third action in the first session.

```text
morning step 3 · Undo. The rule calls for 1 guest, 4 seats left. The report shows 1 guest, 4 seats left. Match.
```

Try `spec/cart-flow.blastospec` in both places to check a shopping cart. Adding two free samples to one should leave three items. Even if the price stays at zero, losing those items is a mismatch. To compare a change, append a second report from the same target. A changed starting point, action order or quantity sent to the app invalidates the comparison. Run `node ai/test-steps.mjs` to try these failures.

These version 4 examples use revision 1. Pick `python` or `javascript` for either example, or `class-page` for Spec’s offline browser measurement of the class. That measurement uses refresh for Reset. Keep scenario IDs, observations and decisions local. The assistant can explain these sequences. It cannot draft a sequence or choose a question from it.

## How the assistant chooses

- Supply one to 64 saved reply files after the local review file. Each file must be regular UTF-8 JSON up to 8 KiB. The tool checks every reply, even a repeat. Invalid files, conflicting uses of a scenario ID, extra fields or a stale revision cause exit 1 with no draft.
- The local file holds the operation, version, revision, up to 64 covered IDs with their inputs and up to 64 deferred inputs. Keep these lists separate from the prompt. A covered ID is reserved. Covered and deferred inputs stay hidden under any name, even if the fields are reordered.
- For the class, prefer a full room, then an empty room. For a positive order, prefer a full discount, then a fraction of a cent, then no discount. For the catalog, consider any uncovered item. Ignore other suggestions. Break ties by scenario ID in ascending order. The result is always an empty list or one draft.

### When should the assistant stay quiet?

Two teachers see the same four arrivals. One wants a reminder about the last seat. The other wants to keep checking people in. The assistant stays quiet for both. Only one teacher gets what they want.

Run `node ai/evaluate.mjs` to compare taking the first valid suggestion with reviewing all the saved replies. A match means asking about the requested inputs or staying quiet when no question was wanted. The [exercise](evaluate.mjs) scores two sets of handwritten tasks separately.

| Synthetic tasks | First valid | Local review | Wanted questions shown | Correct silences |
| --- | ---: | ---: | ---: | ---: |
| Class and shop examples used to develop the priorities | 4/12 | 11/12 | 6/7 | 5/5 |
| Separate class, shop and catalog examples | 1/12 | 10/12 | 4/6 | 6/6 |

In the second set, review avoided five repeats, three deferred questions and one unwanted interruption. It missed the reminder and put a full discount ahead of a rounding question the shop owner wanted first. These preferences are hypothetical. The exercise measures selection on saved replies. It cannot tell us how a model or real users would respond.

Malformed JSON, a stale revision and an approval field are separate failures. None counts as silence. The exercise also measures each complete prompt in UTF-8 bytes, including the final newline, with a 512-byte test budget. Only the reviewed context goes to the prompt command.

### Would a reminder at another price help?

In each of five more batches, two fictional owners get the same suggestions. One wants a reminder at another price. The other wants quiet or a different question. For example, after pausing 100% off 249 cents, only one wants to discuss 251 cents. Run `node ai/evaluate.mjs` to score all ten preferences with [each choice](#pause-one-price-or-both).

| Full discounts paused | Wanted reminders | Other wanted questions | Correct silences | Interruptions | Wrong question | Missed in silence |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| First price only | 5 | 0 | 0 | 3 | 2 | 0 |
| Every listed price | 0 | 2 | 3 | 0 | 2 | 3 |

An interruption (`noise`) means the owner wanted quiet. A wrong question (`lowerPriority`) means they wanted a different one. Pausing every listed price let two owners discuss rounding or no discount first. The same two questions displaced wanted reminders for two other owners. Reversing the replies changed no result. The shop prompt stayed at 509 UTF-8 bytes. Only the test sees the preferences. No model ran.

### Ask at a third price or wait?

Two owners have paused the same two full discounts. A third price arrives. One wants a reminder. The other wants quiet or a question about a different discount. Run `node ai/evaluate.mjs` to score four new pairs of fictional owners. Each pair gets the same saved replies.

| Full discounts paused | Wanted reminders | Other wanted questions | Correct silences | Interruptions | Wrong question | Missed in silence |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| First two prices | 4 | 0 | 0 | 2 | 2 | 0 |
| All three prices | 0 | 2 | 2 | 0 | 2 | 2 |

Waiting avoided two interruptions and left room for two wanted questions about rounding or no discount. It also missed four wanted reminders, twice in silence and twice by asking a different question.

Later, [reopening one earlier price](#reopen-one-of-three-prices) brought back that exact question in all four batches. We scored the third price separately from this owner action. Reversing the replies changed nothing. The shop prompt stayed at 509 UTF-8 bytes including the final newline. Only the test sees the preferences. No model ran and the default stays the same.

### Ask about rounding or wait?

Run `node ai/evaluate.mjs` for four batches [missing a reply](#what-if-the-reply-for-501-cents-is-missing). In each, one fictional owner wants rounding, one wants quiet and one wants the full discount they reopened.

| Choice | Wanted questions | Correct silences | Interruptions | Wrong question | Missed in silence |
| --- | ---: | ---: | ---: | ---: | ---: |
| Ask about rounding | 4 | 0 | 4 | 4 | 0 |
| Pause rounding too | 0 | 4 | 0 | 0 | 8 |

Neither choice could bring back the missing question. In a separate check, restoring the reply under a new name brought it back in all four batches with either choice. Only the test sees these preferences. The shop prompt stayed at 509 UTF-8 bytes including the final newline. No model ran. The owner still decides how to price the order.

### Does renaming a reply help?

Run `node ai/evaluate.mjs` to [reopen two full discounts](#which-reopened-price-comes-first) in four batches. In each batch, two fictional owners each want a different price first. A third wants rounding or quiet.

Changing one scenario ID switched the question in two batches. One went from 500 to 501 cents and the other from 835 to 820. Two owners gained the question they wanted and two lost it. Both runs gave **four wanted questions, six wrong questions and two interruptions** across the same 12 preferences.

Keeping both names changed the first question in just **one of four** batches compared with the original replies. Adding `early` alongside `second` moved 501 cents ahead of 500. Adding `second` alongside `early` left 835 cents first. One owner gained their preferred question and one lost it. To put off 501 cents under both names, list `{"cents":501,"pct":100}` just once in `deferred`.

Pausing either full discount left the other open. Pausing both still allowed rounding at the same price. Only the test saw the preferences. The shop prompt stayed at 509 UTF-8 bytes including the final newline. No model ran.

## Ask a question without sharing the app

A teacher wants to review what a visitor sees when the class is full. The assistant can ask about a full room without seeing who came to class or how the app counts seats.

Try the [offline exercise](check-focus.mjs) from the repository root with Node 24 and the source build.

```sh
cargo build --release --locked
node ai/check-focus.mjs
```

A temporary project contains a class, a shop and an unrelated file. One lookup uses `blasto map --find`. For a reader without the CLI, a trusted local tool saves a map and checks it against the project with `--check` before handing it over. Keep the files unchanged during that handoff. A saved map on its own cannot prove it is up to date.

Both paths require one public function in the expected file with the exact signature. They select a reviewed context for that operation. The map, paths, comments, code, tests and owner decisions stay out of the prompt. The exercise stops on a skipped file, duplicate match or changed signature. Even changing just the calculation makes the saved map stale.

| Local input | Bytes read from the map | Complete prompt |
| --- | ---: | ---: |
| Lookup for the class | 282 | 463 bytes |
| Lookup for the shop | 281 | 509 bytes |
| Saved map of all three files | 1,123 | Same prompt for each operation |

These are UTF-8 bytes including the last newline. The 512-byte cap applies to each prompt in this exercise. The lookup sizes count the JSON output. The compiler still reads the project locally.

Both paths made identical prompts and gave the same results on six new sets of handwritten replies. Review asked about the full room and rounding on a 305-cent order. It correctly stayed quiet twice. It missed a last-seat reminder and asked about a 240-cent order when the owner wanted the 480-cent order first. These preferences are hypothetical. No model ran and no decision changed.

## Where AI fits

```sh
node ai/propose.mjs ai/room-context.json
node ai/propose.mjs ai/room-context.json --reply ai/room-reply.json
node ai/test.mjs
```

The first command prints the prompt a model could receive. A person reviews the context first. Use the exact purpose in the [class](room-context.json), [shop](context.json) or [catalog](catalog-context.json) file. The preview takes the description and limits from the program’s fixed list. It checks the operation, format version and revision. Keep source, logs, credentials, examples and answers out.

Try adding “Two arrivals leave three seats.” to the purpose in a disposable copy. Run the first command on that copy. Expect exit 1, an empty prompt and a short error that omits the note. The same check applies to saved replies and local review. Restore the original wording to continue. A new purpose needs a code review.

The second command checks the shape of a single reply and prints a draft **without checking coverage**. A reply supplies an ID and inputs. The tool builds the question from a fixed template. The third command tests both modes and local selection. Use `--review` to decide what to show. Run `node ai/test-define.mjs` to test the separate decision format.

## Check the draft with Blasto Spec

In a [combined checkout](../docs/handoffs/README.md#check-all-three-together), check the context and covered cases against a trusted Spec revision. A matching number alone cannot establish that a file is current. To pass just the selected proposal to Spec, use a fresh directory and stop if the list is empty.

```sh
work=$(mktemp -d)
node ai/propose.mjs ai/room-context.json --review ai/room-review.json ai/room-reply.json > "$work/list.json" &&
node -e 'const list = require(process.argv[1]); if (list.length !== 1) process.exit(1); console.log(JSON.stringify(list[0]))' "$work/list.json" > "$work/draft.json" &&
node spec/check.mjs spec/room.blastospec --proposal "$work/draft.json"
```

Expect `review-needed` and exit 3. The teacher can record five arrivals and zero seats left as a new example for review. This spec checks numbers. A message or a waiting list needs its own decision and checks.

Run `node ai/check-workstreams.mjs` with all three projects, the source-built CLI and Python 3.11 or newer. It compares the measured results with the teacher’s examples. A temporary program reports four seats left after two arrivals. The original correctly reports three. Neither run checks the message on the page.

The [Spec preview](https://github.com/blastoinc/blasto/pull/137) supplies a version 2 plan with IDs and inputs for separate Python and [Blasto runners](https://github.com/blastoinc/blasto/pull/138). The integration check compares those cases with the local review file and selects each target independently. It rejects a stale report even if the example ID and expected answer stayed the same. Keep the plan, the baseline differences and both programs’ results out of prompts. Blasto’s version 1 reports still rely on a separately checked mapping between IDs and inputs.

The separate version 3 catalog check uses Python and all four Blasto targets. Swapping a zero price and a missing price must fail two examples. Turning the unknown price into zero must fail one. Keep the decision and the actual result local. The [catalog review file](catalog-review.json) needs only the IDs and inputs.
