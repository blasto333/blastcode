# Blasto · Language, Spec and AI plan

**Keep business rules when code changes.** A tour operator sells three tickets. A guide rides free. The app must reserve four seats. Counting tickets gives a sensible answer to the wrong question. [Our vision](GOALS.md) is to surface that assumption, capture the owner’s rule and check it whenever the app changes.

### From a missing rule to a checked change

| Step | What the owner should see | Where we are |
| --- | --- | --- |
| Surface a decision | “Does the guide ride on the same bus?” Leave the answer open until the owner decides. | The [offline assistant](ai/README.md#ask-about-a-tour) checks handwritten suggestions. With two guides assigned it asks how many ride, even after a yes. It skips decisions the owner settled or set aside. |
| Record the rule | “Everyone who rides needs a seat.” Keep examples with and without guides. | A person wrote the [tour spec](spec/website/tour.blastospec). The [class and shop preview](ai/README.md#draft-a-specification-from-decisions) drafts examples from supplied answers. |
| Check the app | Show where a change breaks the rule and why. Three seats would leave one rider behind. | The [site test](spec/website/test-tour.mjs) reproduces the mistake in a sample app and checks the corrected calculation on native and WASI builds. |
| Review a fix | Try a suggestion on a copy. Keep the original rule and tests. Show changes and ask before release. | [Compare the saved repair](docs/CHANGE_REVIEW.md). This is a separate step. |

**Two guides assigned.** Four guests need five seats when one guide rides out and six if both ride back. The [offline review](ai/README.md#the-ride-back) checks both saved suggestions before showing one question. An answer or deferral applies only to that leg. Neither prompt includes rider counts or seat totals. The three saved website examples still count only people on board.

**Which question first?** The [local choice](ai/README.md#choose-which-ride-to-discuss-first) breaks a tie between two questions. The default is the way out. On [16 synthetic trips](ai/README.md#does-the-order-help), the choice gave two more wanted return questions and one fewer wanted outward question. Check both orders against all 36 pairs of states. Neither can reopen a deferred decision or change the prompts.

**Ask or wait?** [Stay with one ride](ai/README.md#stay-with-one-ride) using `--only return` or `--only outward`. The default still asks about the other ride if it has the only useful suggestion. On [16 fresh trips](ai/README.md#ask-about-the-other-ride-or-wait), waiting avoided three interruptions and missed seven wanted questions.

**Pause both questions?** Use [`deferred` for each ride](ai/README.md#pause-both-questions) that can wait. On [16 synthetic trips](ai/README.md#what-changes-when-both-questions-wait), pausing both avoided three interruptions but lost five wanted questions.

**Resume one ride?** A [local reminder](ai/README.md#resume-one-ride-with-a-reminder) can ask about the guides even when the suggestion misses them. On [16 fresh trips](ai/README.md#when-does-a-reminder-help), reminders recovered three wanted questions and added one interruption. Keep the default until operators weigh in.

**Ask again?** On [eight second visits with an open count](ai/README.md#ask-again-on-the-next-visit), repeating the question helped four times and interrupted four times. On [12 fresh visits with an open count](ai/README.md#ask-again-after-a-guide-confirms), waiting for the first guide to confirm a seat avoided four interruptions and missed four wanted reminders compared with asking every time. All three choices respected pauses and settled counts. Only the test remembers earlier visits.

**A guide withdraws.** In [18 scored synthetic visits](ai/README.md#ask-again-after-a-guide-withdraws), asking after a withdrawal as well as a confirmation recovered two wanted questions and added two interruptions. Two more cases had no stated preference.

**The suggestion changes.** On [eight synthetic trips](ai/README.md#ask-again-when-the-suggestion-changes), the count stayed open and the suggestion changed from silence or paid tickets to guides. Asking again helped four times and interrupted three times. One dispatcher was undecided.

**The suggestion returns.** When the reply [went quiet and then mentioned guides again](ai/README.md#ask-again-when-the-guide-suggestion-returns), repeating helped twice and interrupted twice on four synthetic trips. The count stayed open and the other ride stayed on hold. Keep the default until operators weigh in.

**[Rebuild and test from Spec](#rebuild-and-test-from-spec).** Start with one rule. Work toward rebuilding a whole app without its old code. Use independent tests to catch a rewrite that makes the same mistake. Require a separate review before changing a rule or shipping new code.

**Web service modules.** The source preview adds REST modules for Apple, finance, support, shipping, media, maps and weather. Each call goes through `blasto:http`, so a native program and a Cloudflare Worker send the same request. Keys stay in environment variables. A base URL variable can point a module at a mock server. See [web service modules](docs/language/sdks.md). Next, add more operations only when a sample program needs them.

**Language decision.** One Rust parser accepts one language in `.blasto` files. The earlier grammar is gone. There is no fallback parser, compatibility flag or optional TypeScript frontend. When adding a feature, start with how a TypeScript developer would write it. Keep Blasto’s precise integers, checked operations and explicit handling of missing values. The parser generates safe Rust and Rust builds native code or WebAssembly. Compiling a Blasto program requires no Node.js installation. We never execute model-generated JavaScript.

[The syntax guide](docs/language/syntax.md) describes what the development compiler accepts. The rest of this plan includes proposals and performance targets. The compiler and examples in this checkout must be used together.

**Source preview.** A program can read a Gmail, Outlook or Fastmail inbox, save a draft and send a reply. The same REST style covers Docs, Sheets, Calendar, shops, social apps and office tools. IMAP and SMTP stay native. See the [standard library](docs/language/stdlib.md).

**Source preview.** A program can import a reusable `.blasto` library with `pkg:owner/repo@v1`. The compiler pins the commit in `blasto.lock`. `blasto:` stays reserved for modules that ship with the compiler. The same package source builds for a native program and a Cloudflare Worker. See [Import a package](docs/language/packages.md).

## Phase 2 SDKs

The source preview adds dedicated modules for PostgreSQL, MySQL, MongoDB on Workers, Kafka, RabbitMQ, SQS, Supabase, Firebase, Auth0, Clerk, S3, R2, Datadog, Sentry and PagerDuty. Native programs use the matching Rust package. Workers use REST or a binding, so native crates stay out of the Worker build. Redis was already complete. Mock servers cover the REST path and the Google Cloud, Azure, DigitalOcean, Bunny, Dropbox, Drive and Memcached modules. The [sandbox guide](docs/live-sandbox-testing.md) lists the read-only live checks. Remaining work is live checks against Kafka and RabbitMQ. Nothing is published.

## Keep the public vision current

Review the homepage against the language, Spec, AI and Blasto Vibe plans daily. Keep released features, limited previews and longer-term goals distinct. Use the [updates page](https://blasto.dev/updates/) and [RSS feed](https://blasto.dev/updates/feed.xml) to show the evidence behind that progress. Each day has one stable link and a public source. Follow the editorial and build checks before publishing.

### Write the website in Blasto

**Goal.** Write all website logic in `.blasto` files. Every HTML page now has a Blasto source in the site build, including the guide, contact page and 404. The greeting calculation also uses Blasto. In the source build, the compiled blog program renders the [blog index](https://blasto.dev/blog/) and [first article](https://blasto.dev/blog/the-last-table/) from a [reviewed JSON snapshot](https://blasto.dev/blog/the-last-table/) exported from a local Cloudflare D1 database. Serve static pages. Keep database access out of page requests. Review the public text and links before replacing the snapshot.

**Move one job at a time.** Today [browser JavaScript](https://blasto.dev/app.js) runs controls and starts prebuilt demos. The Worker checks requests and supplies the clock. Node.js drives builds and prepares files. Move decisions into Blasto as the language can express them. Keep the browser, file and platform operations in small adapters. Compare native and WASI output, check escaping, and try each interaction on a phone and desktop before replacing its old implementation.

## Three independent projects

Keep the language useful on its own. Let people check apps written in different languages against the same specification and choose whether to involve an assistant. The [class app, Spec and AI](docs/handoffs/README.md) are separate source previews. Each can run against saved examples while the others change.

**Let the owner choose the scope.** A single rule should stay useful on its own. The preview checks individual operations and short sequences. Next, let a feature group related rules, then let an app combine those groups without copying them. Run one rule, one feature or the full set. A rule must give the same result alone and in a group with the same inputs and starting state. Report passed, failed and unchecked cases separately. Keep open decisions visible. Never count a skipped case or an unanswered question as a pass. App-wide coverage is a goal and cannot establish that every possible behavior is correct.

**One command in every package.** The source build includes `blasto spec check` for formats 1 through 4. Keep reports portable and compare the native command with the Node reference on the same cases. Verify the CLI alone without a toolchain on PATH and check package launchers. Never make a model, a registry or a report runner a requirement for validation. Verify every channel at release time before advertising availability.

**Explain a spec in plain words.** The source preview of [`blasto spec describe`](spec/README.md#describe-an-app-in-plain-words) summarizes purpose and users, actions, safety and runtime, and open questions offline. The same inputs should give the same output even with no programs on PATH. Only `--ai` sends the files to a model. Keep it separate from checks. A description never validates or approves a rule. Next, have people compare descriptions from several models with the original specs, in English and Spanish.

**Ask one question offline.** The source preview of [`blasto spec ask`](spec/README.md#ask-a-question-about-the-specs) reads the same spec files, finds matching rules and writes an answer that cites those items. It never calls a model. A how-many question counts distinct matches, such as sign-up methods. Keep answers grounded in the files. Next, try real product specs in English and Spanish.

**Use blasto.dev as a real project.** The [first website spec](spec/website/) checks four cart totals in whole dollars and four greeting request outcomes. The [source preview](spec/README.md#check-both-website-rules-together) uses `blasto spec check` with `--also` to check the two drafts together. A group can include up to eight single-call specs. [Try a shop with three rules](spec/README.md#check-three-shop-rules). The sample reports should give the same results together and separately. The [replay guide](spec/README.md#include-the-restaurant) covers all five rules. The website’s optional Chromium check compares four totals at desktop and phone widths. It also checks that a late answer stays hidden after a price edit. Next, check switching examples while an answer is on the way. Keep the video player, navigation and remaining pages visible as separate review work.

1. **Blasto** runs the seat calculation. Check all six counts from zero through five on native, WASI, a local Worker and the browser module. At five arrivals the sample app should block another check-in. **Undo** should free one seat. The [compiler preview](https://github.com/blastoinc/blasto/pull/138) uses `export function` to share the public calculation between a Worker and the browser. Keep private helpers out of the bundle and enforce the guest limit on both targets.
2. **Blasto Spec** compares measured results with the two approved examples. Check that zero arrivals leave five seats and two leave three. Changing the maximum from five to four must still require review even when both examples pass.
   The [Spec preview](https://github.com/blastoinc/blasto/pull/137) can send just the calls and limits to Blasto and Python programs. Check each version 2 report against the chosen target, exact inputs and units. Keep checking the older version 1 input mapping separately until both projects agree to retire it.
3. **Blasto AI** ranks [saved suggestions](ai/README.md) locally. Check that it picks at most one question, skips covered or deferred inputs even under another name and stays quiet when nothing needs review. Keep approved answers and app results out of the prompt. Append a synthetic private note to the class purpose and try the shop description in its place. Both must fail with empty output and no copy of the text in the error. Measure whether a question helped the owner separately from whether its format was valid.

   The [offline map comparison](ai/README.md#ask-a-question-without-sharing-the-app) checks two public functions. Require the same prompt within 512 bytes for a live lookup and a verified snapshot. Count wanted questions, wrong choices, missed questions and correct silences separately. Repeat on new tasks before changing the priorities.

From the repository root, use Node 24 to ask about the fifth guest without calling a model.

```sh
node ai/propose.mjs ai/room-context.json --review ai/room-review.json ai/room-reply.json
```

Expect a list with one question and no answer. In a local copy of the review file, add `{"guests": 5}` to `deferred`. Repeat with that copy and expect `[]`. The approved examples stay unchanged.

### Rebuild and test from Spec

**Goal.** A versioned, language-independent spec describes the inputs, allowed values, results, errors and changes to saved data. Include permissions and side effects where they matter. Separate required behavior from examples, open questions and implementation choices. A partial spec should identify exactly what it covers.

1. **Define.** Ask the owner to settle missing or conflicting rules before generating the affected behavior. Preserve the previous approved revision. A working app can supply observations, never approval.
2. **Build.** Give a builder the approved rules and interfaces. Start in an empty directory. A compiler can translate supported rules directly. An optional AI or developer could implement the rest. Report unsupported rules and leave the corresponding work incomplete.
3. **Test independently.** Derive checks from the rules before inspecting the new implementation. Reserve separate examples, boundaries, failure cases and sequences of actions. Keep their expected results, the checking tools and the approved spec outside the builder’s control. Run freshly built code in isolation. Record the build, revision, target, actual inputs and outputs.
4. **Compare.** Test each implementation against the approved behavior, even when both agree. Report failures, skipped checks and undecided cases separately. Reject changes that rewrite the tests to make a build pass. Review the result before replacing anything.

**First evidence.** The [class experiment](ai/README.md#rebuild-and-test-a-seat-counter) combines a checked interface with one separate sample rule. Two saved examples miss a broken counter. Six independent checks catch it. This tests one small calculation. The rule is experimental and the current Spec file alone cannot generate the app.

**Next milestone.** Define a portable rule format with Spec. Regenerate the same calculation in two languages without reading either implementation. Change the capacity in a separate trial revision, rebuild both and reject stale results. Then try a complete check-in and Undo sequence. Keep deployment, data migration and changes to approved behavior separate.

### From a question to a decision

The [offline draft command](ai/README.md#draft-a-specification-from-decisions) takes separate owner decisions for the class or shop. Check the resulting examples against independently written Spec fixtures. Adding one arrival must preserve the previous cases, advance the revision and require review. Reject stale revisions, duplicate inputs, model replies and measured reports. Leave the counter at five arrivals, the wording and any waiting list [open for the teacher](ai/QUESTIONS.md).

The [version 3 catalog preview](https://github.com/blastoinc/blasto/pull/137) distinguishes a free item from an item with no known price. Check the three lookups on Python and each of the [four Blasto targets](https://github.com/blastoinc/blasto/pull/138). Reject a zero substituted for a missing price. A failed query must produce no report. The assistant should stay quiet for all three covered inputs.

The [local explanation](ai/README.md#explain-what-the-app-did) compares reports for one target with the same trusted decisions. Require the exact inputs, operation, revision and bounds. Check each direction. Counting pairs and then counting people should show a correction for two arrivals. Reversing the reports should reveal a new failure. A bad second report must suppress the whole explanation. Keep it out of model requests.

[Check two sets of carts and greetings](ai/README.md#check-two-sets-of-carts-and-greetings). Swap POST and HEAD request numbers in the first greeting. [Compare the folders](ai/README.md#did-the-second-cart-stop-charging-for-free-items). Show the corrected cart and the failed second visit. Only call the visit a new failure after restoring the first request numbers. Keep paths and reported values private.

[Check all three restaurant rules](ai/README.md#check-all-three-restaurant-rules) from one folder summary. Show which rule and target failed even when another report is missing. A stale input should skip only its own report. Keep the other failures visible and the owner’s decisions separate.

For [the last table](ai/README.md#did-anyone-get-a-confirmation), flag the missing confirmation when two parties ask and neither gets a reply. [Check native and WASI together](ai/README.md#check-both-confirmation-reports). If both miss the table, show both failures. Correct one and keep the other visible. Two confirmations exceed the allowed range. Skip all three examples for that target and keep the other reports available. Leave bookings with the restaurant.

For [the restaurant’s Reserve link](ai/README.md#did-reserve-appear-too-soon), [check both versions](ai/README.md#check-both-reserve-reports). If one shows the link too soon (`unchecked`) and the other hides a verified link (`ready`), show both failures. A stale input should skip all four examples on that target. Keep the other result visible even if the test build report is missing. Leave verification with the owner.

For [the restaurant’s private test build](ai/README.md#did-the-test-build-wait-for-approval), distinguish an unchecked report from a failed `pending` example. When [checking both builds](ai/README.md#check-both-restaurant-builds-together), a missing report or stale input should skip all four examples for that target. Keep the other target’s result visible even if the Reserve report is missing. Leave approval with the owner.

For [the tour builds](ai/README.md#which-tour-build-missed-a-seat), make both builds miss a seat in one booking and only WASI miss a seat in another. Repeat with native as the only failure on the second booking. Distinguish two different wrong answers from the same wrong answer. Withhold both results if a guide count or a whole report is missing. Keep counts and paths private.

For [two website carts](ai/README.md#which-cart-still-charges-for-free-items), use both failure lists from Spec. Equal totals can still be wrong. Correct the free items in just one report, switch the order and check that the explanation points to the remaining failure each time. Withhold the comparison if either report is missing or invalid. Keep totals and paths out of the explanation.

The [inspection command](ai/README.md#inspect-an-existing-app) joins a checked report with the local review. Require exact agreement on covered IDs and inputs regardless of order. If a known example fails, explain it and withhold the next question. Try the class and shop candidates separately. A 50-cent charge for half of 100 cents leaves the 101-cent rounding rule open.

For a migration, compare the latest price in Spec’s read-only SQLite example with Python and each Blasto target. Pin the source and destination separately. Spec’s `--compare` must flag an old price of 200 cents when the current price is zero, even when only the source is wrong. Ask separately what an existing receipt should show.

For [ordered actions](ai/README.md#check-each-step), start each scenario fresh. Check the starting display and both the saved values and display after each action. A broken Undo must fail before Reset. Losing two free items must fail even at zero cents. Reject changed starting values, step order or arguments. The version 4 preview explains these reports locally. Before asking questions about a sequence, agree with Spec on how to match the entire history through a step and how to represent an unavailable action.

### Next steps for the assistant

1. **Understand one task.** For a new app, ask who needs it and what they should see. For an existing app, start with one example the owner permits us to inspect. Remove private details first. Record what the app did separately from what the owner wants.
2. **Test the questions with people.** Compare the current priorities with new, independently labeled tasks. Count missed questions, repeats and interruptions. Ask a teacher whether a reminder with one seat left is helpful. Test wording and buttons separately from numbers.
3. **Verify a proposed change.** Keep the approved revision and tests outside the edit. Have an independent runner record the exact inputs, target and results for both versions. Show a wrong calculation failing and a narrow fix passing the same cases. Reject stale results and changes to protected tests. Review the change separately from any decision to release it.

[Install the CLI](#11-installation-and-package-manager-rollout) · [Blasto Heal and the worked repair example](#blasto-heal) · [Deployment, concurrency, Docker, Workers and assembly targets](#10-deploy-one-web-application-across-hosts)

The [design notebook](BRAINSTORM.md) collects language proposals, the [Restless research notes](BRAINSTORM.md#notes-from-restless) and [error sources](BRAINSTORM.md#where-errors-come-from). Track proposed features separately from verified behavior.

## Blasto Vibe

[Blasto Vibe](https://blasto.dev/vibe/) is a private workspace available by invitation. [Our goals for Vibe](GOALS.md#blasto-vibe) guide the next steps. Bring Blasto AI, Blasto Spec and the language together in one browser dashboard. Show each app’s live version, pending changes, checks and recent releases. Keep each tool usable independently.

### How the restaurant grows

[Our Website Started in a Facebook Group.](https://blasto.dev/blog/the-last-table/) follows Alder & Ember, a fictional Wagyu steakhouse. In the [walkthrough](docs/showcases/steakhouse.md) the owners describe changes in plain English. A developer should be able to open the same revision in an editor. Both views should agree on the approved rules and which checks passed, failed or went unchecked.

The [offline source preview](spec/README.md#include-the-restaurant) tests eight combinations of yes or no inputs across two rules. We plan to test the full steps below.

| What the owners want | What to check before release |
| --- | --- |
| A website | Guide the owner through choosing a hosting service. Check the menu, hours and directions on a phone. Check that a guest cannot open the private preview and that only an approved version goes live. |
| Reservations | Show **Reserve** only for a verified OpenTable link for this restaurant. Hide it after a change until the owner verifies the new destination. Follow the link to OpenTable for confirmation. |
| Accurate hours on Google | Claim an existing Google Business Profile. Create one only if missing. Leave verification to the owner and compare the hours and URL with the site. |
| iOS and Android apps | Reuse the approved menu, hours and booking rule in both mobile apps. Change tomorrow’s side once. Check all three previews and confirm tonight’s menu is unchanged. |
| Private testing | Require a connected build service account and approval for that build. Check iOS in TestFlight and Android in Google Play internal testing. Each public release needs separate approval. |

### Test the last table

The [three counts](spec/README.md#include-the-restaurant) check one call at a time on native and WASI. OpenTable handles bookings in the story. If the restaurant ever runs its own booking system, test these cases against a single source of reservations with synthetic data.

- Send two simultaneous requests for the same table and time. Try web against iOS, web against Android, then iOS against Android. Exactly one party gets a confirmation. A fresh read finds one booking.
- Drop the successful reply after the booking is saved. Retry with the same request ID and require the original confirmation number and one booking. Reuse that ID for a different time and reject the request without changing either time slot.
- Hand a new maintainer the revision, tests, open questions and recovery steps without guest data or credentials. Replay the tests on a private copy. Roll back the app and verify the confirmed booking survives.

### Opinionated defaults and your own tools

**Starting fresh.** Offer one recommended workflow. Blasto AI uses the project map to find the relevant code and asks about missing decisions. Blasto Spec records approved answers as examples. Blasto builds and tests a private preview. If a check fails, try a narrow repair on a copy and show the difference for review. Keep AI optional.

**Bringing an existing app.** Let teams keep their language, repository, editor, coding assistant, test runner and deployment pipeline. Connect tools one at a time through documented interfaces for source revisions, check reports and release status. A team could start by checking one rule with Spec while its existing pipeline still builds and deploys the app.

**Prove the tools work together.** Check the same class rule in Blasto and Python. Compare measurements for the exact inputs and revision. Repeat after editing outside Blasto Vibe. Reject stale reports and show missing checks as unchecked. A connected tool cannot grant itself access, change the approved rule or turn a passing test into deployment permission.

### What each app needs

**Planned.** Pick the app, environment and task once. Build a fresh view from its saved setup each time you develop, build or deploy. A person can inspect the whole app. An assistant should get only the details needed for the current task. [Try two sample apps offline](ai/README.md#review-an-apps-services).

| Task for Alder & Ember | What the offline sample shows | What Blasto Vibe should do next |
| --- | --- | --- |
| Develop | Hosted menu preview with the group label **Menu preview**. | Show the proposed menu on web and mobile. Keep the live site separate. |
| Build | A build service is suggested for the mobile apps. No connection or secret reference yet. | Ask whether the restaurant already has an account. |
| Deploy | Hosted restaurant site with the app label **Dining site**. | Show the intended site and revision for review. |

Switch to the shop and the build question should disappear. The shop sample already lists a build service. Its catalog uses the account label **Catalog archive**. The restaurant should inherit none of the shop’s connections or labels.

**Keep an inventory per app.** List connections by service, account and environment. Show which are suggested, connected, expired or disconnected. List dependencies such as packages, build tools and cloud resources with their purpose, version where relevant and the tasks that need them. List secret names, where each is stored, who uses it and whether it’s available. Show what would break before removing a connection or rotating a secret. Recheck the inventory against the project and provider before a job. Stop and ask if a required link is missing, stale or ambiguous.

**Offer to set up a service.** Explain why the service fits, what it costs and what access it needs. Offer to reuse an existing connection or pick another service. If the owner chooses to sign up, an agent should start the provider’s supported setup flow with approval. Hand sign-in, identity checks, terms, billing and permission grants to the owner. Where assisted signup isn’t supported, open the official setup page and wait. Resume from the same step after a cancellation or retry. Check for an existing account again before creating anything. Confirm the intended account with a read-only check before marking it connected.

**Keep three secret stores under the owner’s control.** Give each app, app group and account a separate space in an owner-managed vault. Default to the app. Sharing a group or account entry requires an explicit link to that app, environment and task. Never search wider scopes by name. The same label in two places must never select a different key. Prefer short-lived access. Only the approved job should receive what it needs, when it needs it. Keep values out of chat, model prompts, repositories, build output, logs and previews.

**Verify isolation.** Switch apps, environments and models mid-task. Rebuild the context and drop any previous access. Test a missing connection, cancelled signup, expired access, a rotated key and removal from a group. A revoked link must block new use. Check that retrying never creates a duplicate account or starts a paid job. Record who approved each change without recording secret values. The offline example uses fixed labels and saved suggestions. Connecting real services, storing secrets and running jobs remain future work.

### Bring your own AI

Blasto AI would guide the work. Each owner chooses the model behind it. Connect a local model through an owner-controlled runner or use your own provider account, such as OpenAI, Anthropic or Google. Let each project set its own model, allowed data and spending limit. Show the proposed context before the first request or a provider change. Never silently fall back to another provider. Keep provider credentials outside project code and previews.

Store approved decisions, specs, tests and change history with the project so a new model or teammate can pick up the work without the original chat. Verify that switching models leaves those records intact. Disconnect all models and confirm that editing, building and checking still work.

### Your private workspace

**The owner stays in control.** Each owner has a private workspace and decides who can open it. Blasto will provide the software and versioned updates. There is no central Blasto account to sign up for. Project data and credentials stay under the owner’s control.

**Make the first setup easy.** Confirm the costs, sign in and open a private dashboard. Try a sample project without an AI key. Test setup from a clean start, including a cancelled one. Explain how to update, export and uninstall without deleting any connected apps. Offer guided setup only after a fresh start and access checks pass.

The workspace and the apps it manages stay separate. One workspace should manage several projects, even when they run in different places. Switching projects must also switch the repository, model context, permissions, previews and release history.

### Where to deploy the apps

Let each project keep the hosting service it already uses. Show the same project view for each one, with a list of supported actions such as preview, deploy and rollback. Show unsupported actions explicitly. Verify each service separately before offering it.

Create a project or connect one existing repository and environment at a time. Start read-only and show the selected account, project, preview or production target, permissions and costs before enabling writes. Disconnecting a project must revoke access and leave the app running.

### Build and verify in stages

1. **Rehearse locally.** Use two sample projects and saved AI suggestions. Edit a disposable copy. Have an independent runner measure the class before and after a change. Catch a broken count and confirm two arrivals leave three seats on the repaired version. A passing count leaves the waiting list decision open.
2. **Protect the workspace.** Check identity and project access on every request, including logs and preview links. Test two owners, revoked access and a copied link. Keep private previews separate from the editor. Use sample data. Keep secrets out of the browser, model prompts, logs and builds. Show what a model will receive and require opt-in before sending it.
3. **Keep each job separate.** Builds and previews must never affect the workspace or another project. Block network access by default. Give jobs no production data or deployment keys. Limit time, CPU, memory, output and spending. Cancel a runaway job and check the next project starts clean. Keep builds turned off until these limits are enforced. The current [Worker adapter](docs/language/worker.md#what-blasto-builds) assumes trusted code. Keep public demos prebuilt.
4. **Review and release.** Reject edits to protected tests, approved rules or permissions from a proposed fix. Show the exact revision, target and check results. Require separate approval to change a rule or publish a build. Reject stale approvals. Record who released each version and rehearse restoring the previous one.
5. **Update without disrupting apps.** Offer a guided update with release notes, checks for new permissions, a backup and a health check. Verify the release before installation. Keep each project’s compiler version pinned. Test a failed upgrade and restore the previous workspace, including projects, decisions and access settings. Verify that no live app was redeployed. Let owners export their work and continue with the CLI.

## Source preview after 0.5.0

[Search a list](docs/language/syntax.md#check-some-or-all-prices) with `some`, `every` or `find`. Each callback must answer true or false. The first decisive answer stops the search. The full list length still counts toward the loop limit. Require an explicit fallback or an `else` branch for `find`. Guard only the last lookup in a chain. Use `.toString()` for explicit conversion of integers, booleans or strings.

Keep the [native and WASI cases](verification/syntax/v2.json) aligned, including empty lists, zero, false, early matches and rejected calls. On fresh model tasks, measure how often a program gives the intended answer separately from how often it compiles.

## Source preview after 0.6.0

[Language and type foundations](docs/language/types.md) add `float`, `bytes`, `Map`, `Set`, `enum` with a checked `match`, and type parameters on helpers and interfaces. They become plain safe Rust with no new packages. A float is never infinite or `NaN`. Maps and sets are sorted, so every target prints the same answer. [Records, lists, maps and sets can go inside each other](docs/language/types.md#put-records-and-lists-inside-each-other), and `JSON.stringify` and `JSON.parse` keep every level. Lists gain methods to [sort, group and pair](docs/language/syntax.md#sort-group-and-pair-a-list). `blasto:csv`, `blasto:yaml` and `blasto:toml` read and write [files from other tools](docs/language/core-modules.md#spreadsheets). A helper that returns a bare list and an interface that contains itself are still open work.

Next, let interfaces hold lists and other interfaces, then return lists from helpers. Decide whether maps can be read from JSON. Extend repair tools to these files only after each rewrite has its own checks.

## What works in Blasto 0.5.0

[Build from this checkout](#11-installation-and-package-manager-rollout) with `cargo build --release --locked`. Use `target/release/blasto` wherever an example says `blasto`. For an installed CLI, use [Blasto 0.7.0](README.md#get-blasto). See [the language guide](docs/language/), [package status](README.md#get-blasto) and [decisions to review](REVIEW.md).

- [Try a guest list](examples/gate.blasto) with `target/release/blasto run examples/gate.blasto -- Alex 4 3`. Change the last number to 5 to see `Waitlist`. Programs can now take typed inputs, compare values and choose a result with `if` and `else`.
- [Fix a cart total](docs/language/fix.md) with `blasto fix`. A failing test triggers one request to a chosen local or hosted model, or a check of a saved suggestion. Blasto verifies all tests on native and WebAssembly builds. Only `--apply` writes a verified change and keeps the original in a backup.
- [Watch a native server](docs/language/web.md#spot-a-server-problem) for panics, repeated failures or slow replies. [Save one incident](examples/alerts/) per service, handler, revision and event from local reports, filtered OpenTelemetry logs or custom New Relic and Datadog webhooks. An alert cannot run a command or request a fix.
- [Turn a wrong browser result into a test](examples/browser-repair/) on a copy in the same development checkout. Reproduce the exact failure on native and WebAssembly builds, check a saved reply or choose a local model, then rerun the browser test.
- [Connect AI and GitHub](docs/language/connect.md). The CLI stores a provider and model outside the project and uses GitHub CLI for sign-in. A local owner can confirm a draft with `--pr` or preselect an exact repository with `--auto-pr`. The automatic path needs a reproduced arithmetic crash, independent tests and a matching personal repository on `main`. One attempt per repository and commit. Neither path merges or deploys.
- [Collect filtered cloud events](examples/alerts/CLOUD.md) using signed-in Cloudflare, AWS, Azure or Google Cloud tools. Keep the receiver away from the serving process. [Preview the queue](examples/alerts/QUEUE.md) first. Only an explicitly enabled worker gets model and GitHub access. The alert carries no input values. The owner must provide a reproducing test.
- Next, test each sender on a real account with synthetic incidents and verify rate limits and deletion. Explore vendor sign-in where a registered application can request narrow read access. Before expanding automatic triggers, verify that the test reproduces the reported incident, keep the owner's cost cap and stop if deployment or branch has changed.
- [Watch the 32-second vision film](https://blasto.dev/blasto.mp4) or [see how a fix reaches review](https://blasto.dev/blasto/#walkthrough) in a separate five-step illustration. It uses a saved example. The page cannot start a workflow, contact a model or change the repository.
- [Test the project examples in CI](docs/GITHUB_ACTIONS.md#from-ci-to-a-reviewed-fix) on each PR and push to `main`. Only a push to `main` with an eligible failure gets a manual repair link. The owner starts a new run against current source without importing any PR artifacts. A separate choice enables one repair attempt after a failed test. The default is a runner-local Qwen model, with optional Anthropic, OpenAI or Gemini access through the `blasto-models` environment. The [setup helper](.github/Blasto-Models.py) checks required review and branch restrictions before saving keys. The default run only tests. When the owner selects **Try a fix**, [Auto PR](docs/GITHUB_ACTIONS.md#open-a-draft-pr-for-a-real-regression) defaults to a draft for a verified real failure. Clear Auto PR for a patch only. A separate read-only job rechecks the exact reply on a fresh checkout. Only the final job can write one calculation on a new branch. Real regressions stay red. The demo cannot open a PR. Live changes require independent opt-in. Human approval is required for sensitive behavior such as authentication, payments and permissions.
- [Fill a missing calculation](docs/language/generation.md) with `blasto generate`. Mark one expression `?body`, supply expected answers and verify the result before inserting it.
- [Import one typed PHP function](docs/language/migration.md). The compiler reads a small subset of PHP as text. Unsupported code produces an error.
- [Call Blasto from JavaScript](docs/language/cli.md#call-blasto-from-javascript). Use `--emit=browser --function seating` for the [ticket desk](examples/browser/). The seat count stays on the device until the customer asks the server for a price.
- [Build a Cloudflare Worker](docs/language/worker.md) with `--emit=worker`. Use one file for a native server, WebAssembly command and local Worker. The [cart example](examples/migration/) reuses an imported PHP calculation.

- [Typed GET routes](docs/language/web.md) such as `@GET("/menu", "item")` generate a standalone native web server. [Route metadata](docs/language/web.md#inspect-routes-as-json) lets coding agents construct requests directly. The [Linux x64 SDK](packaging/sdk/) includes the development tools and precompiled server libraries for offline work.
- [Language documentation](docs/language/) is the current reference. Use the local guide until a published web copy is available. CI compiles each documented program and verifies output on both native and WASI. JSON examples are checked against real CLI responses.
- The source preview generates a second bundle in [`docs/generated/`](docs/language/generated.md) from `blasto doc --reference`. `--cli` and the `commands` list in `--reference` include every help command with `category`, `flags` and runnable `examples`. CI fails if that bundle drifts or if an [examples/docs](examples/docs/) program fails. On `main`, the docs workflow uploads the bundle and can notify the website build.
- `blasto doc` type-checks one file, pairs `///` descriptions with parsed signatures and generates Markdown or versioned JSON. It excludes function bodies. Treat comments as untrusted input. [The guide](docs/language/documentation.md) explains how agents can look up a function by name.
- `test(actual === expected);` declares a comparison at file scope. `check` validates it. `blasto test` skips the application entry point and reports failures with the line, expression, expected value and actual value. Add `--target wasm32-wasip1` to run tests on WASI.
- [Helper coverage](docs/language/cli.md#see-which-helpers-ran) counts calls while tests run. Keep counters out of ordinary builds. [Test suggestions](docs/language/fix.md#find-a-missing-test) accept one to four sets of literal inputs for one typed helper. Only the signature goes to a chosen model. Check types and remove repeats locally. The programmer supplies expected answers from the requirements. Next, measure how many reviewed examples catch a deliberately introduced mistake compared with a set written by hand.
- `blasto replay` reproduces failures on both targets and exports a versioned request for one selected arithmetic helper with a final `return` expression. The reply names the final expression and carries a SHA-256 revision of the entire source. A change to any source byte invalidates the saved reply.
- Replay and generation leave the source file unchanged. Verification permits a single replacement expression and rejects extra statements, helper calls, changed expectations, runtime failures and disagreements between native and WASI. Local model calls use the Ollama or OpenAI-compatible protocol on loopback. The model server is a separate trust decision and may forward prompts. [Hosted models](docs/language/fix.md#use-a-hosted-model) require `--remote` and an API key. OpenAI, Anthropic and Google Gemini each get one bounded request without the file path, revision or `--hidden-tests` examples.

- Test programs have a five-second deadline and 1 MiB per output stream. By default compilation and execution happen on the host. The [Linux SDK](docs/language/sdk.md#check-a-fix-in-docker) offers `--isolate` for native or WASI tests, offline replay and saved fixes or generated expressions. [Isolated replay](docs/language/sdk.md#reproduce-the-bug-before-asking-for-a-fix) returns a failure report before any model request. Check a saved reply in a new container. Use `fix` or `generate` for extra tests. Docker must enforce the network, CPU, memory, process and scratch-space limits. The worker checks its environment before receiving bounded source and reply bytes. It cannot call a model, write a project file or publish anything.
- [CI](tests/repair.mjs) checks the five-case demo, a deliberately stale reply and several bad edits. It also creates a separate 606-case fixture and checks the proposed calculation against it on both targets.

**Local project map.** [Search by exact name](docs/language/documentation.md#find-a-function-in-a-project) across `.blasto` files. The CLI saves declarations and same-file relationships in a private cache, reads local bytes again for freshness and parses changed files. A separate `--save` exports a [portable map](examples/shopping/blasto-map.json) for file-only agents. `--check` detects stale snapshots without modifying them. Only a unique lookup can print the selected source or optional owner-written notes. Notes can name external classes, table columns, dependencies and rules. Keep the notes separate from compiler facts. The command does not inspect databases, call models or expand `fix` requests.

Next, compare full and selected context across three model families with two sizes each. Count all tool and retry tokens. Track missing information and incorrect answers. Measure first lookup, repeat lookup and a one-file change before adding an editor file watcher. If a watcher misses an event, rescan before trusting the index. For local imports, the source preview follows named calls and refreshes affected entries when a library changes. Offer a read-only tool interface once the CLI is stable.

**Documentation roadmap.** Connect each example to the function it exercises. Add per-function selection and structured parameter, result and error fields when the language can represent them. For larger programs, let agents request only the changed declarations. Test that changing a type updates the output and that broken examples fail CI.

**Development preview.** [Separate the model call from verification](docs/language/repair.md#ask-for-a-suggestion-between-two-checks). For a direct integer example, `propose` checks the report against the source and sends one request to a local Ollama or OpenAI-compatible server. It cannot run the program. Verify the saved JSON reply with `replay --isolate`. Reject changed inputs, requests for another function and edits outside the expression. Test both adapters with simulated replies and the Linux SDK with Docker.

**Next milestone.** Keep the same review boundary when considering hosted services. Preserve typed source spans for local variables and expressions. Compare edits on held-out tests and measure failures with real model servers. Keep remote access and production changes disabled by default.

**Current measurement.** The [benchmark](benchmarks/) compares one small calculation with handwritten Rust. It checks results and measures build time, program startup and repeated calculations separately. See the [review](REVIEW.md) for a first run. The larger search workload below remains a goal.

## Development priorities

**Shared calculations (source preview).** Build [one seat counter](examples/check-in/) for the command line, WASI, a Worker and the browser. Check every count, the route limit and recovery after bad input. Export only reviewed functions and interfaces. Check both browser artifacts for private text in debug and release builds. Test the same four builds on [a price history](examples/catalog/). Check that `findLast` keeps zero separate from a missing value, stops on the latest matching entry and handles malformed input explicitly. Reject out-of-range item numbers before calling the lookup and check that OpenAPI describes both ends. The [market](examples/market/) uses a typed order and a named import. Keep resolution local to the entry folder and its children. Check visibility, source positions, duplicate names and cycles. Compare fresh and repeated lookup after a library changes. Use [market measurements](benchmarks/market/) to track build time, one order from startup to exit, repeated calls to loaded adapters, memory and bytes. Compare each target with its own baseline.

**First priority.** Help small open models read, write and repair complete programs. The first milestone is a reliable TypeScript-style language on Linux and WebAssembly. Make the compiler, tests, guides, web examples, importers, packaging and AI tools agree on exactly what the language accepts.

1. **One grammar.** Use [core syntax v2](verification/syntax/) and the [EBNF grammar](docs/language/syntax.md#compact-grammar). Accepted programs must give the same answers on native and WASI. Reject old forms at the source location. Check every project template and code generator with this compiler.
2. **Familiar APIs.** Prefer `function`, `const`, `let`, `return`, `string`, `boolean`, `void`, interfaces, typed arrays and object literals. Support early returns, ternaries, bounded loops, string interpolation, `console.log`, `.length`, `.includes()`, `.map()`, `.filter()` and `.reduce()`. Use local type inference where safe and require typed function boundaries. Verify overflow, indexing and failure handling independently.
3. **Compiler guidance.** Show the source location and one actionable [correction](docs/ERROR_HELP.md). Check suggested edits on a copy and keep the original failure visible. Offer a short offline guide with `doc --agent`, machine-readable calls with `doc --builtins` and signatures with `doc file.blasto --json`. Pair named inputs with checked code using `doc --read-prompt file.blasto --json -- args`. Test each change with a new task.
4. **Limited edits.** A model can see a whole function. Accept only an approved expression, leave tests intact and verify the source revision. Check original failures and independent tests on both targets. Never infer that a successful type check means the bug was fixed.
5. **Real applications.** Use the same helpers in a file-processing tool and a web app. Recheck copied and borrowed values, UTF-8, malformed inputs and empty arrays. The [saved order check](examples/market/README.md#add-up-saved-orders) and the market route share a typed subtotal. Keep the result all-or-nothing for malformed input. Consider traits when two implementations need the same behavior. Continue the [verified compiler research](verification/rattle/COMPILER.md) separately.

### How we measure progress

Use [the comparison with TypeScript](benchmarks/open-model/typescript/). Freeze new tasks, expected outputs, exact model versions, prompts and budgets before collecting replies. Compare at least three small open model families at two sizes each. Keep benchmark programs, answers and related variants out of [training data](benchmarks/open-model/training-v2/). A set examined to improve the compiler becomes a development set. Use fresh unseen programs for the next claim.

- **Reading.** Predict exact output without executing code. Check order, capitalization, spacing and newlines. Record tool-assisted answers separately.
- **Writing.** Count static checks, correct input types, full signatures, builds and actual behavior separately. Run reviewed Blasto answers with isolation and limits on native Linux and WASI. Apply real TypeScript strict checking with `noEmit`. Leave TypeScript behavior unscored. Never execute generated JavaScript.
- **Repair.** Compare a whole-function answer with a narrow replacement. Restrict what actually changes and count truncation, unsafe edits, build errors and wrong answers. Report first attempts separately from those helped by a compiler suggestion.
- **Project benchmarks.** [Compare three sizes](benchmarks/open-model/project-tasks/) for output prediction, building from a request and editing one helper. Compare filenames alone, a saved map and a live CLI map. Supply the right file separately to distinguish lookup from understanding. Record mentions, successful selections and correct answers separately. Replay the fixed cases weekly with 48 extra inputs from a recorded seed. Add fresh projects and test cross-file dependencies when the language supports them. Collect new answers for TypeScript-style Blasto before drawing conclusions from the earlier study.
- **Training examples.** [Export programs and expected results](benchmarks/open-model/training-v2/) by size. Keep related exercises together and [public examples](benchmarks/open-model/training-v2/external/) separate. Use independent tests on native and WASI in isolation. Review any new helpers in a draft PR. Limit owner-approved generation to one request for up to eight helpers. Defer the proposed increase to four paid requests for separate review.
- **Cost.** Record generation time, build speed, run time and prompt and output tokens separately. Count retries. Report model-by-model gains and losses, including regressions on previous tasks.
- **Acceptance.** Aim for 80% on at least 30 new tasks per skill, with at most one compiler correction for writing. This is a target. Keep LoRA optional and compare each adapter with the best untuned guide.

Use [the GitHub Actions recipes](benchmarks/open-model/RECIPES.md) to compare short programs and projects. For [several printed lines](benchmarks/open-model/lines/), recheck the references weekly. Count correct file choices and exact output separately. Repeat with a new set of at least 32 programs per skill, then try the same file choices inside a complete repair. Compare the adapter against a single worked example before changing any defaults.

### What the evidence says

**Historical comparison.** [PR #117](https://github.com/blastoinc/blasto/blob/203c9df3f12365b463ad1925835cf2310002d1b6/experiments/typescript-blasto/FOUR-WAY.md) compared six models on 192 attempts per skill. The earlier language yielded 2 complete programs, the TypeScript-style experiment 6 and its expanded version 11. Exact reading went from 16 to 18. No Blasto repair passed the behavior tests. Of 94 statically valid TypeScript writing answers, 31 had the requested signature. Some accepted repairs silently removed output. The Rust parser now handles early returns, template strings and calls to helpers returning `void`. Replaying the familiar-API replies through this compiler kept the 11 working programs. Three more answers compiled but had the wrong signature.

**Separate six-model run.** On [new questions](benchmarks/open-model/typescript/) with 48 attempts per skill, Blasto got 11 exact predictions, 13 complete programs and 11 repairs passing the frozen tests. Only 10 repairs passed the extra boundary cases added afterward. TypeScript got 11 exact predictions and 46 statically valid programs with the requested signature. Its behavior is unknown. Rechecking the same Blasto answers after enabling checked string addition let six more compile. Supporting `charAt` allowed one more. All seven still failed behavior tests. Check what each output means, especially order and capitalization. The different tasks, models and repair prompts prevent a direct comparison with PR #117.

**Earlier guide and training studies.** These used the previous language. [Four examples](benchmarks/open-model/FOCUS.md) reached 22 complete programs in 32 attempts in one study, but [an independent repeat](benchmarks/open-model/REPEAT.md) found no first-answer advantage over the longer guide. A [six-model trial](benchmarks/open-model/compact/) also found no overall writing gain. The [text adapter](benchmarks/open-model/EXPERIMENTS.md#text-adapter) helped some writing tasks and hurt reading. Treat these as leads to retest. Keep the [earlier syntax trials](benchmarks/open-model/compact/SYNTAX.md) as research history.

## What changed in 0.5.0

- [Read expenses](examples/expenses.blasto) with checked decimal conversion. Exercise all eight integer types and both text representations on native and WASI. Keep AI edits limited to numeric conversions. Explain common assignment and text errors with examples from [compiler help](docs/ERROR_HELP.md). Next, measure whether one hint fixes a failed first answer.

- [Count a guest list](examples/guests.blasto) with `line.split(",")` and a read-only list argument. Check [the functions](tests/functions.mjs), PHP imports and the [catalog](docs/language/cli.md#look-up-library-functions) on native and WASI. Reject attempts to edit the borrowed list and test the limits before accepting larger input.

- [Check each price](examples/affordable.blasto) with `for (const price of prices)` and an `if` block. Use `else if` and `else` to choose another path. Loops support `break` and `continue`. An array loop reserves its full length even on an early exit. Counted `for` and `while` loops count each entry. Each run, test or web request shares a million iterations across loops.
- [Add three prices](examples/order.blasto) with `for (let i = 0; i < prices.length; i++)`. Use `let` for the running total. Check empty inputs, early returns and overflow in release builds. Keep the restrictions on which expressions a repair or generation request can change.
- [Run examples written above a function](docs/EXAMPLE_TESTS.md), [find callers, web routes and tests or generate OpenAPI](docs/language/documentation.md), and [check Worker compatibility](docs/language/worker.md#check-before-building) before building. Related tests show possible paths. Coverage counts actual calls.
- [Explore small inputs](docs/EXPLORE.md) for a false rule or two different answers. Keep the expected answer under human control. [Compare changes](docs/CHANGE_REVIEW.md) before opening a draft. The strict check permits one result expression.
- [Explain common compiler errors](docs/ERROR_HELP.md) with a local hint and reference link. [Rehearse one incident](examples/alerts/README.md#follow-a-crash-to-a-draft) using an invented empty cart, a private queue and simulated GitHub responses. Keep the original app running throughout.

## The performance demonstration

Give a coding agent one million product records and a fixed workload of search queries. Ask it to optimize the search function for offline use on a named laptop. Check the top ten results against a reference implementation, including ties, missing products and Unicode text. Keep the test corpus and benchmarks outside the model’s edit permissions.

For the [ranking experiment](GOALS.md#how-blasto-helps-ai-write-faster-code), profile a baseline that sorts all matches. Give the model the ranking function, types, tie-breaking rule and profile. Allow edits only to that function. Compare a candidate that keeps the best ten matches during the scan against the baseline. Require identical ordered results, including ties across tenth and eleventh place. Measure both the ranking step and the full query so a local speedup can be distinguished from a faster search.

Start with an illustrative budget of 50 ms at the 95th percentile. Publish hardware details, dataset size, index build time, cold and warm latency, memory use, model costs and the fastest correct baseline. Compare the native and browser builds separately. This experiment requires collections, string operations, profiling and a model interface. It is a target for the general-purpose phase.

## First end-to-end milestone

**A cart that adds up correctly.** Start with three $5 items. An incorrect cart returns $8. Show the failing test, the one-line suggestion and the tests protecting other orders. The [repair walkthrough](docs/language/fix.md) already runs offline with a saved reply. The [imported cart](examples/migration/cart.blasto) demonstrates the correct function on the command line, in the browser and on a local server. The [imported repair check](examples/migration/#repair-an-imported-cart) injects a mistake in a copy, rejects a guess that fails for a different price, then checks the saved multiplication fix against PHP on native, WASI, the browser build, native HTTP and local Workers. CI runs the browser module in Node.js. The [Chromium check](docs/language/migration.md#check-the-repaired-cart-in-a-browser) loads it in a real page and compares the same five orders. The [local cart preview](docs/language/migration.md#keep-the-cart-open-while-you-edit) keeps the original address and all five answers during failed or superseded builds. The [Linux test](examples/migration/test-cart-dev.py) loads a verified offline repair on the same address. This is a cart-specific Python host for compiled CGI. Next, design a reusable development mode with independent checks supplied by each project. Keep any production rollout separate.

### Build in this order

| Priority | Recommendation | Acceptance test |
| --- | --- | --- |
| 1 | Keep the specification aligned with the TypeScript-style grammar. Define integer widths, rounding, overflow, evaluation order, ownership and error behavior. Keep worked examples in the compiler test suite. | A valid program gives the same result in debug, release and Wasm builds. Invalid programs produce stable error codes and source locations. |
| 2 | Keep the compiler in Rust and generate safe Rust. Keep source locations through every transformation so a model can fix the original expression. | An ownership error in converted code points to the Blasto expression and its original PHP source line. |
| 3 | Give models and editors one versioned interface through `blasto check --json`. Include error codes, expected types, allowed operations and the source revision. | Two different provider adapters can consume the same diagnostic. An old reply fails cleanly after the source changes. |
| 4 | Make failed repairs reproducible with `blasto replay`. Save a minimized input, toolchain version, fixture references and patch. Use synthetic examples by default and exclude credentials and raw production bodies. | With networking disabled, replay reproduces the original failure, checks the repair and detects any attempt to perform a live write. |
| 5 | Measure generation, compilation and execution separately. Publish raw benchmark inputs and results with each release. | A contributor can rerun the [first experiment](#first-experiment) and identify whether a slowdown came from model calls, compilation or the generated program. |

### A concrete correctness check

A correct shopping cart returns $15 for three $5 items, $0 for none and $8 for one $8 item. A suggestion that always returns $15 should fail. Keep more challenging cases outside the model's view. The [pricing regression suite](examples/migration/) separately compares 606 cases, including large inputs, with an independent reference calculation.

### After the core works

- **Make deployment compatibility visible before building.** Have `blasto doctor --target=cloudflare-workers` trace unsupported dependencies to the importing function. For a native libcurl dependency, suggest the portable HTTP client and explain any options Fetch cannot preserve.
- **Review permission changes like API changes.** Compare the network, file, database and model access of a candidate build with the previous release, including transitive dependencies. Block automatic repair if the update expands access.
- **Generate OpenAPI from typed routes.** Use one set of request and response types for validation, API documentation and client bindings. Run the same contract tests against Docker, Apache, Nginx and a staging Worker.
- **Start migration with one read-only endpoint.** Compare the PHP and Blasto responses on sanitized fixtures, then route a small share of traffic to the new service. Keep a switch back to PHP until error rates and latency meet the application's existing requirements.

Keep direct LLVM emission, a public package registry and additional language importers on the [roadmap](#6-build-sequence-and-acceptance-criteria). Revisit them when profiling shows a compiler bottleneck, teams need to distribute packages, or the PHP conversion suite demonstrates reliable coverage, respectively.

## 1. What to prove

### Keep the language small

Give each common task one obvious spelling. Keep the same syntax in hand-written and AI-generated programs. Require explicit conversions between text and numbers, a real boolean for conditions and a clear boundary around changes to state. Avoid aliases, hidden variables, automatic truthiness and multiple ways to call the same function. A single file needs no namespace, trait or project setup.

**Working order.** Use the [syntax guide](docs/language/syntax.md) and executable examples for current behavior. Try the same examples as command-line programs and on the web.

1. Count a few orders with a counted loop, a running total and a small array. Check empty arrays, bounds, overflow and short-circuit evaluation on native and WebAssembly builds.
2. [Group functions in one file](examples/totals.blasto) with one prefix. `cart.total` and `invoice.total` are distinct at compile time, including in tests, docs and coverage. The built-in namespaces stay reserved. Keep web entry points and repair targets unqualified. Later, specify which names a file can export and reject ambiguous imports. Start without wildcard imports.
3. The latest checkout [keeps a name and price in one record](examples/products.blasto), checks each required field and can encode arrays of records as JSON. In 0.5.0, [a helper can accept and return a record](examples/tea.blasto) described by an `interface`. Fields stay read-only. Keep web and command-line inputs simple. In a [growable list](examples/groceries.blasto), change an item by position even when names repeat. The limits are 1,024 items and 1 MiB of UTF-8 text per list. The preview can now handle missing items, damaged input and rejected list edits. A program can distinguish a size limit from bad data without showing private input. Add exact decimal money only with documented currency, rounding and overflow rules.
4. Introduce traits only when two implementations need the same behavior. A delivery service might offer one operation to quote shipping. Prefer explicit implementations and compile-time selection. Reject missing or conflicting methods. Keep inheritance and implicit conversions out of the first version.
5. The development CLI shows signatures and can trace direct and indirect callers, routes and related tests in one file. Extend this map across modules when imports arrive. Label static references separately from measured coverage. Bind edits to the source revision, name the permitted function and reject changes to tests, permissions and unrelated code. Measure the cost and success rate of repairs against examples the model never sees.

Review every new feature against a small example. Keep it only if it solves a common problem without creating competing spellings or surprising behavior.

### Reuse tested functions on a list

The source preview after 0.5.0 lets a [guest list](examples/guest-names.blasto) use `map(cleanName)` and `filter(hasName)`. Accept a helper by name wherever an array method takes an arrow. Resolve the helper in this file at compile time. Keep the starting value for `reduce` and explicit handling of a missing `find` result. Check [caller lists and coverage](tests/named_callbacks.rs) so a change to a helper leads back to the right tests.

### Read a single JSON object

In the source preview after 0.5.0, [read a ticket](examples/read-ticket.blasto) with `const ticket: Ticket = JSON.parse(saved);`. Reuse the same field checks as `Ticket[]`. For input that might be wrong, use an `if` binding and decide what to show in `else`. Keep inputs bounded to 1 MiB and reject extra fields or a second value. Match results on native, WASI and browser builds. Nested objects remain outside this preview.

### A shopping list that remembers your changes

In the [browser example](examples/shopping/), add milk and bread, mark the milk as bought, close the app and reopen it. The check mark should still be there. Blasto handles each record. JavaScript manages the growing list and saves it in the browser. The next test is to do the same work in a standalone Blasto program.

1. The current checkout can [walk through a fixed list](examples/affordable.blasto) and make decisions for each item. Test the same rules on native and WebAssembly.
2. [Check off the second carton of milk](examples/groceries.blasto). A list of records can start empty. The [same operations](tests/growable.mjs) run as native code, a WASI program and a browser function. Test repeated names, item positions, size limits and a clean call after a failure.
3. [Read yesterday’s list](examples/reload.blasto) with `JSON.parse` and add bread. Compare the [same saved text](tests/decode.mjs) on native, WASI and browser builds. Reject damaged data before returning a list.
4. [Read a real file](examples/pantry.blasto) through `@stdin` on `main`. The shell chooses the input and a separate output file. [Match native and WASI](tests/streams.mjs) on repeated items, malformed input, UTF-8, line endings and byte limits.
5. Save a separate copy with `blasto run --save-as`. Reject existing names and incomplete or oversized output. Test that an interrupted save leaves the prior list readable.
6. [Tell an empty list from a damaged one](examples/first-item.blasto) using `if (const items: string[] = JSON.parse(saved))`. [Stop a bad save](examples/check-list.blasto) with `fail`. Check strict reads, both branches, item limits, error messages and successful reuse of the browser function after a bad input.
7. [Handle a missing menu item](examples/menu.blasto) with `if (const name = names[position])`. Use the same guarded form when an integer might not fit. Compare [six requests](tests/menu-cases.mjs) across the standalone server, CGI and a locally loaded Worker. Check native, WASI and browser builds for strict errors, successful reads and fallback values.
8. [Try to remove a missing item](examples/remove-item.blasto) with `if (cart.tryRemove(1))`. Require a final `else`. Check that a rejected `tryPush`, `trySet` or `tryRemove` preserves the contents, count and text budget. Test reuse after a failed update on native, WASI and browser builds.
9. [Find the bad item](docs/language/cli.md#find-the-bad-item) in a saved list. Strict native and WASI commands identify the first problem and count items from 1. Check malformed strings, wrong types, field errors and list limits. Never copy values or unknown field names into the message. Keep guarded reads quiet.
10. [Ask for a smaller list](docs/language/syntax.md#check-the-list-size) with `else (const tooBig)` after a guarded JSON read. Check both limits, scope and a single evaluation. Compare native, WASI and browser answers for wrong types, a bad item at position 1,025 and an extra valid item. Verify that either failure cancels a save.
11. Next, connect browser storage to the checked list. Test reopening the last good list after bad input, denied storage or a failed save. Keep storage access explicit. Server storage needs its own permission checks.

### Language influences

Make TypeScript familiarity a design constraint. Start with the call a model already knows, such as `name.trim()`, and give it precise behavior. Use Rust’s ownership checks, Go’s integrated build and test tools, Python’s direct examples and Erlang’s isolation of failures. Keep types explicit at public boundaries. Make diagnostics point to the Blasto source, including across generated wrappers. Add a debugger mapping and a profiler example for one hot function.

A model should be able to generate, check, and repair one unit of a program with very little context. A compiled program should run at close to the speed of equivalent hand-written Rust with the model disconnected. Measure both claims independently.

Build one demonstration around an imported PHP function. Show a wrong cart total, the evidence sent to the model, the proposed edit and the checks before restarting the development server. Disconnect the model and run the CLI, server and browser again.

## 2. Give models a compiler interface

Use the [same grammar](verification/syntax/) for generated programs, imports, project templates and hand-written code. Keep familiar names and measure token costs with multiple tokenizers. A model can request a signature, propose an expression and see a checked result. Extend this with inferred types and exact source spans when available. Keep the editable region independent of how much context a model sees.

The [generation example](examples/generation/) asks for the cost of two $5 tickets. The marker `?body` is a blank for one calculation.

```text
function quote(quantity: u32, price: u32): u32 {
    return ?body;
}
test(quote(2, 5) === 10);
```

The proposal is `quantity * price`. Blasto checks the surrounding program, tries the expression and runs the original tests on both targets. A normal build rejects a remaining blank. The [agent guide](docs/language/generation.md) includes the exact JSON request and reply.

Future versions should include the types of local variables, ownership constraints and permitted effects at each blank. Identify which properties are proved, checked at runtime or only sampled.

### Compare the cart calculation in Blasto and Rust with Rattle

- [Linux PR checks](.github/workflows/build.yml) read the expression in the [cart](examples/empty-cart.blasto) and its generated Rust separately. Use the type-checked helper’s location and signature. Accept only the reviewed multiplication of two unsigned 32-bit inputs. Require the generated [proof file](verification/rattle/Cart.antt) to match the reviewed copy byte for byte.
- On Linux and WASI, require the original program to print zero, 41 calls to return the expected answers and release builds to handle the last safe two-item price and the first price that overflows.
- Rebuild the inspected Rust directly on the same host. Require exact matches with the release output for the demo and a copy with command-line inputs. On each target try seven products, six overflows and three invalid calls. Treat matching files as evidence from a single run.
- After relevant changes reach protected `main`, [build AnTT from a pinned Rattle commit](.github/workflows/rattle.yml). Check agreement of the two models, the zero and one item rules and two size bounds. Check the exact result at or below a limit and the absence of a result above it for any quantity. Require the second checker to accept all nineteen proofs. Changing one operator must break agreement. Changing both to addition must break the two rules. Returning zero on overflow must also fail.
- For every positive base, split a product into high and low parts. Prove they recover the total, both parts fit for bounded inputs and a nonzero high part detects overflow exactly. Reject the wrong high or low part and a reversed overflow decision.
- Prove that double the input width holds the full product. For unsigned 32-bit inputs, require the high and low parts of the 64-bit result to agree with the price check. Reject a model that drops the high half. Check the largest price and quantity together on both targets.
- Prove the highest safe price for any unsigned width, including empty carts. For 32-bit inputs, show that checking the price first agrees with checking the high and low parts of the product. Test the Python calculation independently and reject an incorrect limit, an extra dollar and a missing safeguard for zero items.
- Inspect the [Linux x86-64 cart executable](verification/rattle/README.md#check-the-linux-instructions). Require the expected unsigned multiply, jump to the overflow handler, unsigned result and newline. Reject a reversed branch or a changed formatter. Keep this build-specific check separate from the formal proof.
- Next, define the x86-64 register and flag behavior of the inspected multiply and branch, and prove that model agrees with the [bounded arithmetic model](verification/rattle/Cart.antt). Track the [remaining assumptions by target](verification/rattle/COMPILER.md#what-we-have-checked-by-target), including extraction and the path to executable bytes.

### Check a rule before accepting a fix

Blasto 0.5.0 expands [one empty-cart rule](examples/empty-cart.blasto) into 16 ordinary tests. A call for each price keeps the same reporting, coverage and review path as a handwritten example. This checks every value in a small range. A proof for every allowed input, like those explored in [Rattle](https://github.com/anthropics/rattle#overview), is a separate research question.

- Require one direct call with an independent expected answer. Reject empty ranges, more than 256 generated cases across the program and any hidden tests, and values outside the declared input type.
- [Compare native and WASI](tests/repair.mjs) on the first and last prices, including a shortcut that fails only on the last one. Attribute each failure to the original line. Keep private cases out of model requests.
- [Rehearse a draft](tests/draft.py) with a saved suggestion that passes ordinary examples but breaks the rule. Stop before asking for submission. Confirm the corrected draft keeps every check intact.
- [Keep one reviewed example](docs/EXPLORE.md#keep-the-example-as-a-test) in the source preview. Check the first finding again on both targets. Require an explicit answer with `explore --expect` before writing a new `.tests` file. [Reject](tests/explore.mjs) a different call, bad answer, stale file or existing destination. Run the case with `test --extra-tests` or keep it private during repair with `fix --hidden-tests`.
- A single example only covers one input. [Try a broader rule](docs/EXPLORE.md#try-a-few-more-guests) in a separate file before adopting it. Check that both files share the 256-case limit. Measure the cost of wider ranges before increasing the limit.

For larger edits, include only the necessary type definitions, callees' signatures, and minimized examples. Support structured responses when available and a plain-text adapter with strict parsing otherwise. Use stable declaration IDs plus a full source hash to reject stale edits. A model only gets permission to edit the selected subtree.

## 3. Execution and safety

```text
TypeScript-style Blasto in a .blasto file
  → Rust parser checks Blasto grammar, declarations and allowed operations
  → compiler emits safe Rust and a mapping back to Blasto source
  → rustc checks types and borrowing
  → LLVM generates code for the chosen target
  → native executable, assembly listing or WebAssembly
```

Test native Linux and WebAssembly/WASI on the same inputs. Keep browser and Worker bindings small and reviewed. A separate typed intermediate representation is a possible future step. The current path uses Rust for type and ownership checks. Cache compiled dependencies and measure optimized release builds separately.
- Generate a Rust crate with unsafe code forbidden and a small reviewed support library. Map generated diagnostics back to original expressions. Restrict macros, build scripts and dependencies to approved inputs. Generated code must pass Rust checks even when the Blasto checker misses an error.
- Move owned values by default. Permit scoped shared borrows or one exclusive borrow. Initially disallow references escaping their owner, raw pointers, user-defined unsafe blocks, and shared mutable global state. Use checked indexing, explicit copies, deterministic cleanup, Option and Result. Define overflow consistently across debug and release, with explicit wrapping operations.
- Use the [record benchmark](benchmarks/README.md#does-passing-a-whole-product-cost-more) to check short and long names. The latest source borrows named record arguments for a call. Next, measure repeated work on lists and copies made when returning a record. Add tagged unions, pattern matching, modules, generics, byte slices and maps. Start with synchronous functions. Later add structured tasks with cancellation, bounded queues and ownership transfer across tasks.
- Track I/O in signatures. Pure code cannot reach networking, the clock, randomness, files or inference. Pass explicit handles for permitted operations. Enforce external restrictions with process isolation and OS permissions as well.
- Inspect release assembly and allocation counts on hot paths. Prefer contiguous data, preallocated buffers, and borrowing over copying. Measure link-time optimization and profile-guided optimization on real workloads. Only add a direct backend if profiling identifies a specific limitation and independent safety checks are ready.

## 4. Web and packages

| Need | First implementation |
| --- | --- |
| Server | Native executable with routing, typed JSON validation, request limits, deadlines and structured errors using an existing Rust HTTP stack |
| Browser | Compile shared logic to WebAssembly. Keep the DOM and other browser APIs in reviewed host bindings. Exchange only the values needed by the page. |
| Outbound HTTP | Use [one portable HTTP client](#one-httpget-across-targets). Select the platform adapter at build time and expose platform-specific features separately. |
| Package management | Start with local modules and a curated adapter catalog. Lock versions, source hashes, target support, native dependencies, licenses and required capabilities. Provide a frozen offline build from cached sources. |
| Native C library | Wrap a narrow API in a reviewed adapter that owns handles, validates lengths and manages callbacks and cleanup. Prefer a fixed-signature shim for variadic libcurl calls. |

### One http.get across targets

Proposed async usage with a client supplied by the caller and restricted to approved origins.

```text
const response = await http.get(url);
```

Choose the adapter for the deployment target even when the compiler runs on another OS. Include the selected adapter and its native dependencies in the build report. A synchronous call can block a synchronous native thread. On an event loop, require nonblocking I/O and propagate cancellation to the host.

| Target | Default adapter | Async implementation |
| --- | --- | --- |
| Linux and Linux containers | libcurl | Multi interface integrated with the event loop |
| Windows | WinHTTP | Asynchronous request callbacks |
| macOS and iOS | URLSession | Data tasks with cancellation |
| Android | A platform HTTP client through a Kotlin or Java binding | Cancellable requests dispatched off the UI thread |
| Browsers and Cloudflare Workers | Fetch | Host promises and AbortController |
| WASI without a network binding | None | Reject the call at build time and name the missing capability |

Give each adapter a shared suite for transport failures, HTTP status codes, body limits, timeouts, cancellation and redirect policy. Verify TLS by default and recheck allowed destinations on every redirect. Reject unsupported options explicitly. Browser origin restrictions and restricted headers still apply. When a host cannot enforce a requested security policy, fail closed. Add a fixture adapter for reproducible offline tests. See [the concurrency modes](#concurrency-is-a-separate-choice).

The curl command is an application. Import libcurl for HTTP. Link its existing machine code or compile pinned source and its required dependencies for the target. A static build can bundle compatible libraries subject to platform, TLS and license constraints. An assembly listing for the application does not automatically include linked dependencies. Compile dependency sources separately for their listings or disassemble the final linked binary to inspect bundled code.

A wrapper can enforce correct use of a C API. It cannot guarantee the library's internal memory safety. Offer a separate restricted worker process for risky native dependencies and a safe-language HTTP implementation for deployments that exclude in-process C. Avoid promising arbitrary package conversion. Each runtime and ABI needs a supported integration.

## 5. Generation and automatic repair

The preview supports one requested generation or repair at a time. `blasto fix` makes at most one model request, with a 60-second timeout and a 64 KiB request and response limit. Tests use saved answers, simulated local servers and mocked hosted responses. Extra tests are validated before any request and checked on both targets before a repair can be applied. A working protocol does not establish model accuracy. The manual [example workflow](.github/workflows/repair.yml) uses this interface on public test cases. [Owner trials](REVIEW.md#owner-only-example-checks) verified one example with Qwen and Claude. Live draft creation still needs a real regression and an owner request. The steps below describe a future service.

Add **Watch** to run checks on changes and repair reproducible failures. Keep **Infer** separate as an optional runtime call with an explicit permission, typed output validation, timeout, budget and error path. Ordinary binaries work without model access.

1. Run deterministic diagnostics and safe mechanical fixes first. Use compile errors, contracts, property tests, fuzzing and sanitized runtime reports to find failures. Minimize a reproducible example where possible.
2. Send the smallest permitted context to a configured local model or hosted provider. Default private projects to local processing until a remote provider is enabled. Redact secrets and treat logs and package text as untrusted data.
3. Validate the reply against the allowed operation and current revision. Reject changes to tests, contracts, permissions, dependencies and public interfaces in automatic mode. Reject attempts to disable checks.
4. Compile and test in an isolated, resource-limited environment without credentials or network access. Use fixtures for I/O. Run the original failing case, independent regression tests, and relevant performance checks. Stop after two failed model attempts or an earlier cost limit. Preserve the diagnostic and the last working binary.
5. In development, start a replacement process, check readiness, direct new requests to it, and drain old requests. Retain rollback and a patch history. Require explicit handling for state changes, migrations and irreversible side effects. Never replay a real payment or write to test a fix.
6. In production, recover service through known-good rollback or isolation. Send proposed source fixes through review, staged rollout and monitoring. Passing tests cannot certify intent or detect every logic error.

### Blasto Heal

**Restore service first. Repair the code separately.** A request should never wait for a repair model. The application can recover even when inference is unavailable. A separate service called Blasto Heal can then investigate the failure and prepare a change for the normal build and release process.

#### Worked incident · the cart shows $8 instead of $15

An online store returns a successful response with the wrong total. A scheduled check uses a sample cart, knows three $5 items should cost $15 and raises an alert without reading a customer's order.

1. **Contain the failure.** Check the previous release with the same sample. Roll back if policy allows it. Otherwise pause affected writes and alert the operator. Review any charges already made separately.
2. **Reproduce it offline.** Rebuild the exact failing version and confirm it returns $8. Stop if the failure cannot be reproduced.
3. **Ask for one change.** Give the model the signature, the calculation and the failing example. It can suggest `price * quantity`. It cannot edit the test or add a network request.
4. **Check other orders.** Try an empty cart and a different price. Run the original tests and separate cases the model never saw. Test native and WebAssembly builds.
5. **Require review for pricing changes.** Record the incident and tests. A verified suggestion does not authorize a production rollout.

#### What the developer sees

Run the [offline example](examples/repair/) from a prepared source checkout. The following command is available today.

```sh
target/release/blasto fix examples/cart.blasto --reply examples/repair/cart-reply.json
```

```text
total(5, 3) returned 8. Expected 15.
Checking the saved suggestion offline.
- price + quantity
+ price * quantity
All 3 tests passed on native and WebAssembly.
Source unchanged. Use --apply to save a verified fix.
```

The [model option](docs/language/fix.md) requests a fresh suggestion. The [local trial](docs/language/web.md#try-a-fix-on-your-computer) compiles both versions of one pure GET calculation into a temporary server. A separate opt-in and terminal approval enable a trial on every twentieth valid request to that route. A successful response permits manual promotion. A candidate panic or server error reverts to the original. The source and other routes stay unchanged. The production incident service, monitoring, known-good rollback and staged deployment still need implementation.

#### Decide when a model can help

| Signal | Immediate response | When to request a patch |
| --- | --- | --- |
| Compiler or contract failure | Try a deterministic compiler fix and rerun checks. | A small failing case remains and the intended behavior is specified. |
| Slow or unavailable dependency | Enforce a deadline, limit retries and temporarily stop requests to the failing service. | A fixture shows a defect in the caller, such as ignoring cancellation. A provider outage alone needs no code change. |
| Crash, memory growth or latency regression | Isolate the affected build and compare with a known-good version. | A repeatable workload demonstrates the regression. Require correctness checks and repeated measurements on comparable hardware. |
| Intermittent race | Preserve sanitized task ordering and scheduler evidence where available. | A controlled schedule reproduces the failure. Otherwise provide a diagnosis for review. |
| Authorization, payment or data-integrity failure | Deny the risky operation and escalate to the responsible owner. | Only a human-authorized investigation can proceed. Keep automatic deployment disabled. |

A timeout after a write leaves its outcome uncertain. Check the original operation ID with the downstream service. Retry only under an explicit idempotency guarantee. An annotation such as `@heal` marks a function as eligible for diagnosis. It grants no permission to repeat a write.

#### What each component can do

- **Runtime.** Emit a bounded event with build ID, target, stable diagnostic code, function ID, contract ID and a reference to a sanitized fixture. Group repeated events by build and failure signature. Allow one active investigation per group. Keep counts during a cooldown to prevent bursts of model requests.
- **Repair coordinator.** Select the smallest relevant code and type context. Keep private source local by default. Treat logs, user input, comments and dependency text as untrusted data. Permit a hosted provider only under the project's data policy. A provider timeout never authorizes sending private code to a different provider.
- **Model adapter.** Accept a versioned request and return a proposed expression tied to the original revision. Parse the reply as data. A second model may critique it. Neither model can run shell commands, edit policy, sign releases or decide whether the patch passes.
- **Independent verifier.** Reject stale revisions and changes outside the permitted expression. Compare capabilities, including transitive dependencies. Build in a disposable sandbox without credentials or live network access. Keep the test harness, hidden cases and expected results outside the candidate's control. Verify outputs and permitted side effects, so swallowing an error cannot count as success.
- **Release controller.** Check policy and approvals against the exact tested artifact. If the base revision, configuration, dependencies or target changes, invalidate the evidence and rerun verification. Record the decision and the previous known-good artifact for each target.

Store a redacted incident report with the failed invariant, minimal fixture, proposed diff, test results, cost, decision and rollback outcome. Limit access and retention. Reuse prior repairs as suggestions and rerun all checks for the current build. Keep an emergency switch that immediately disables new model calls and automatic rollouts while preserving ordinary service recovery.

#### Choose the level of automation

| Level | Maximum action | Suggested use |
| --- | --- | --- |
| 0 · Off | No Blasto Heal activity. Existing health checks and recovery continue. | Restricted deployments |
| 1 · Diagnose | Explain a failure and attach a reproducer. | Investigation |
| 2 · Propose | Produce a tested patch and review report. | Production default when enabled |
| 3 · Local repair | Apply a verified patch in an isolated development worktree and reload locally. Preserve uncommitted edits. | Opt-in development default |
| 4 · Limited rollout | Allow an independent controller to trial an approved, low-risk artifact on a small traffic share. | Later opt-in for explicitly eligible deployments |

Illustrative policy for a project that opts in. The numbers are starting limits to evaluate.

```toml
[healing]
development_level = 3
production_level = 2
provider = "local"
allow_remote = false
max_attempts_per_incident = 2
max_seconds_per_incident = 120
max_total_tokens_per_incident = 16000
cooldown_seconds = 900
```

Count all provider calls, retries and critiques against the same budget. Enforce a separate project-wide spending limit. Stop at the first exhausted limit and preserve the best diagnostic. Permit a second attempt after an ordinary test failure using a minimal counterexample. Stop immediately on a policy violation, an unexpected side effect or missing evidence. Keep verification cases held back from both attempts.

#### How a limited rollout would work

Consider a read-only search result formatter. A new version mishandles empty results. Once the repair clears review, the controller can run a copy against sanitized requests without serving its output. Check the empty-result contract and compare unaffected outputs against the stable build. Disable all writes during this comparison.

For an eligible service, try 1% of traffic, then 10%, then full rollout. These are example stages. Define the observation period, minimum number of affected requests, error budget and latency limits before starting. Count **empty-result requests** on each target. A thousand successful searches with matches provide no evidence about this bug.

- **Advance** only when the required sample and observation time are met, all critical invariants hold and error and latency budgets pass.
- **Hold** when the affected case is too rare or telemetry is missing. End the trial and restore the prior traffic split if the observation deadline expires. Never infer success from missing data.
- **Roll back** on a critical contract failure or breached guardrail. Verify recovery with the original probe, quarantine the artifact and suspend further automatic attempts for this incident.

Before a trial, test the old release against records, queued messages and cache entries the candidate can produce. Exclude migrations, permission changes, authentication, pricing, payments and irreversible writes from unattended rollout. A pure function may still be high risk because of where it is used.

On native servers and Docker, start a replacement process or container, check readiness and drain old requests. For Cloudflare Workers, build a version in CI and use supported platform deployment controls. For browser Wasm, publish versioned assets and keep older client protocols compatible. Already downloaded clients may keep running old code. Disable level 4 on any host without reliable traffic control, monitoring and rollback.

#### Prototype and release criteria

1. **Offline prototype, in this checkout.** Replay a saved edit against a synthetic pricing fixture, reject deliberately bad alternatives and verify that the original files stay intact. Exercise this in the network-disabled Docker worker. Complete the trust review before recommending third-party programs.
2. **Live model trial.** Use the [model evaluation](#first-experiment) with a local provider and an explicitly permitted hosted provider. Test stale replies, repeated incidents, exhausted budgets, a provider outage and an instruction embedded in a log. Verify that the model cannot expand permissions or edit a test.
3. **Staging drill.** Inject the empty-result bug in a test service. Exercise recovery with the model offline. Withhold telemetry, send only unaffected traffic, introduce a deliberately slow candidate and test an incompatible rollback. Verify the controller holds, rejects or reverts as prescribed.

Report time to restore service separately from time to a verified patch. Track hidden-test regressions, incorrect patches accepted, unnecessary model calls, cost per verified repair and repeat incidents. A fast recovery should receive credit even when the correct decision is to make no code change.

## 6. Build sequence and acceptance criteria

| Phase | Work | Exit test |
| --- | --- | --- |
| 0 · Baseline | Pin toolchain, hardware and workloads. Build the reference Rust implementation and a model evaluation harness. | Repeated runs record tokens, elapsed time, correctness, memory and throughput. |
| 1 · Native core | Implement parser, types, ownership subset, arithmetic, functions, tests, diagnostics, Rust emission and build commands. | Compile the discount CLI and inspect assembly. Reject use-after-move, aliasing, missing error handling and unresolved holes. Test arithmetic boundaries. |
| 2 · Model interface | Add holes, scoped patching, two provider adapters and isolated test runs. | Repair the cart total while rejecting a stale patch, an edit to tests, and an unauthorized effect. Run the experiment below. |
| 3 · Web | Add records, JSON, native routing, single-threaded async, WebAssembly bindings, Docker, proxy templates, a Workers adapter and a development supervisor. | Match shared fixtures across native, browser, Docker, reverse proxies and Workers. Bad builds leave the previous server running. |
| 4 · Packages | Add locked imports and native HTTP adapters for Linux, Windows and Apple platforms. | Rebuild from a populated offline cache. Test timeouts, cancellation, certificate errors, response limits and unsupported browser features. |
| 5 · General use | Extend collections, generics, multithreaded async, CPU parallelism and tooling. Profile and optimize measured bottlenecks. | Ship a file-processing CLI and a concurrent API client alongside the web demo. Run the suite on a second architecture. |

### First experiment

**Offline check in the latest checkout.** [Run the repair benchmark](benchmarks/README.md#check-50-repairs-offline). It introduces five common mistakes into each of ten small calculations. Each program has one visible test. The checker tries a constant answer and a correct formula against that test and three additional inputs. Require 50 rejected shortcuts and 50 verified formulas, without changing any source. Use the five-case run in Linux CI.

**Model experiment still open.** Run 50 seeded bugs across three models with the same retry budget, examples and independent hidden tests. Start each case in a fresh session without the other cases or answers. Keep the bug categories out of requests. The current script can export public inputs and score one saved formula per case. Add clearer task requirements, whole-function comparisons and provider usage records before comparing real models. Compare whole-function edits with typed-hole patches on the same language. Separately compare compact and familiar spelling with identical semantics. Include hand-written Rust for runtime comparisons and model-edited Rust for development comparisons. Charge all context, tool responses and retries. Count failed attempts in total cost. Report results by model and bug category.

| Metric | Proposed decision rule |
| --- | --- |
| Correctness | Require no observed drop in hidden-test pass rate. Report uncertainty and expand the sample if ambiguous. |
| Model efficiency | Target 25% fewer total input and output tokens per successful repair, including failed runs in the numerator. Also measure time to first passing build and cost. |
| Native runtime | Target elapsed time within 10% of equivalent optimized Rust on CPU and JSON workloads using the same algorithms, libraries, hardware and flags. Track peak memory and allocations independently. |
| Web and build speed | Record warm and cold build times, p50 and p99 request latency, throughput, and WebAssembly size and startup. Use a controlled local HTTP fixture. |

These are targets for deciding what to keep. A [first arithmetic benchmark](REVIEW.md#first-speed-measurement) is available. The model, web and application benchmarks remain open.

## 7. Additional ideas worth testing

- **Compiler-generated package guides.** Export a versioned set of signatures, ownership rules, examples and failure modes from installed packages. Give models the exact available APIs.
- **Cost budgets in tests.** Fail a hot-loop benchmark when a patch introduces an allocation. Surface the allocating expression in model diagnostics.
- **Differential replay.** Run the same generated inputs through native and WebAssembly builds and minimize any disagreement into a regression test.
- **Validated optimization proposals.** Let a model propose a faster implementation of a pure function. Compare it to a reference on boundary cases and randomized inputs, benchmark it, and retain the original on uncertainty.

## 8. Convert existing projects and reuse their packages

**In this checkout.** [Tree-sitter’s PHP grammar](https://github.com/tree-sitter/tree-sitter-php) reads the syntax. Blasto checks what each operation means. The [shared driver](src/import.rs) rejects malformed input, displays candidates and blockers, follows selected dependencies and checks the generated TypeScript-style Blasto without running the source. The PHP rules cover typed local values, calls, branches and a small [function library](docs/language/syntax.md#built-in-functions). Keep the existing one-function command and JSON result stable. A language adapter is compiled into the CLI and has no way to load commands from a user's file.

**Finish the PHP subset first.** Grow from the [ticket example](examples/migration/tickets.php). Test another family of everyday PHP functions only when a real program needs it. Define supported types, integer range, ordering, string encoding and error behavior before each mapping. Compare both targets with a pinned PHP runtime. Record at least one refusal where behavior could differ. Keep keyed arrays, nullable results, floating point, objects, classes, general loops, database calls and dynamic execution blocked until there is a faithful representation. Decide on a missing-value type before importing functions such as `strpos` that can return an integer or false.

**Keep the library small.** Use one reviewed Blasto name per operation. Implement it with Rust where the behavior matches, including timing and failure modes that matter to the caller. Test the same code on native and WASI. A PHP name is an importer rule. It does not add a second spelling in Blasto. Do not expose arbitrary Rust symbols. Keep a short compatibility list in the [language guide](docs/language/migration.md).

**Try each feature in our own software.** The homepage builds navigation, section markup, provider choices and package commands using backtick strings, functions, `parts.join("")`, `html.escape` and [HTML templates](docs/language/syntax.md#html-templates). Keep the [table row example](docs/language/syntax.md#put-a-price-in-a-table) in the language guide. Keep [HTML generation in the build](docs/CLOUDFLARE.md). The [ticket page](examples/browser/page.blasto) uses the same template syntax to choose a CGI or Worker price path without rewriting JavaScript. Check both pages on native and WASI builds. Test the prebuilt browser demos, mobile layout and links separately. Next measure binary size and allocations when building larger pages, then compare the cost of reusing the same headings across larger sites.

**Keep templates small.** The development compiler checks `html.template` while building the program. A literal fragment can display a name, choose a branch with a boolean or repeat a fixed or growable list. Use Blasto helpers for calculations. Keep values out of tags, links, scripts and styles. Reject malformed blocks and unrecognized markup. Verify both output targets with special characters, nested branches and the existing loop and text limits. Consider reusable page layouts only when another real page needs them.

**Run a small server example.** The live greeting runs as WebAssembly on Cloudflare. Keep the pages static, the three browser demos prebuilt and only the greeting dynamic. Verify every hour, reject public overrides and compare the greeting with the server clock after publishing. Test the static 404 page and keep the server module outside public assets. This demonstrates one small route. Check costs, error rates and execution limits before extending it.

Start with PHP business logic. Make a PHP application able to adopt one converted function at a time. Distinguish three outcomes in every migration report.

- **Native conversion.** Parse the original program, resolve types and behavior, then emit editable Blasto. The resulting module can run without its old runtime after its dependencies are also converted or replaced.
- **Native binding.** Call an existing compiled library through an approved adapter. This keeps the underlying implementation and its trust requirements.
- **Runtime bridge.** Run unsupported features in the original environment behind a narrow, typed interface. Report every such dependency. Use a restricted worker process by default for legacy or untrusted code. Batch calls to avoid overhead.

| Source ecosystem | Initial conversion scope | Retain or bridge until supported |
| --- | --- | --- |
| PHP / Composer | Typed scalar functions, records, explicit arrays and request validation | Dynamic includes, magic methods, variable variables, framework lifecycle and extensions |
| Python / PyPI | Annotated functions, loops and collections with explicit number semantics | Dynamic imports, monkey patching, native extensions and arbitrary Python objects |
| JavaScript / TypeScript / Node / npm | Type-checked pure TypeScript first, then constrained JavaScript | Prototype mutations, dynamic loading, Node-specific APIs and event-loop behavior |
| Java / JVM | Typed methods, records, enums and explicit collections | Reflection, dynamic class loading and JVM frameworks |
| C# / .NET / NuGet | Typed methods, value types, records and simple generics | Reflection, dynamic dispatch requiring the CLR, framework services and native interop |
| Rust / Cargo | Start with reviewed safe crate adapters. Translate a small source subset only when useful. | Procedural macros, unsafe internals and unsupported ownership patterns |

### Mix languages at module boundaries

Use a typed binding before attempting to translate a working dependency. The [browser runner](https://blasto.dev/runner.js) already lets JavaScript instantiate the three approved WebAssembly examples. It provides a narrow WASI output interface. The [browser compiler](src/browser.rs) now builds a separate JavaScript interface for one typed, value-returning helper. The generated module loads the program once, checks the signature and runs each call in a fresh WASI instance. It accepts strings, booleans and integers. Measure setup time and repeated calls before choosing a lower-level interface. Direct Wasm function exports, multiple functions per build and native bindings are future work.

1. Export the pricing function from a native library using a versioned C ABI. Start with fixed-width numbers, an explicit status code and an output parameter. Generate a matching C header and a test caller. Keep pointer handling in reviewed adapters. Validate the percentage before invoking the pure function.
2. Call that API from a PHP extension or approved FFI host. Keep request handling and database writes in PHP. Reuse the contract for Python, Node, Java and .NET bindings. Test unsupported ABI versions, out-of-range inputs, timeouts, cleanup, cancellation and error propagation. Prevent exceptions and unwinding across the boundary.
3. For strings and arrays, specify encoding, length, ownership, maximum size and the allocator responsible for cleanup. For async calls, define completion, thread affinity and cancellation. Benchmark single calls against batches. Prefer messages to an isolated process for plugins that depend on another runtime or require stronger isolation.
4. Export the same operation to WebAssembly with typed JavaScript bindings. Compare validated requests and errors across PHP, native Blasto and the browser. Keep arbitrary inline foreign code outside the portable language until it has explicit safety, debugging and distribution rules.

### Conversion pipeline

1. Pin the original language version, dependencies, platform and configuration. For PHP include strict typing, integer width and error settings. Inspect source before executing any project code.
2. Parse with an established language frontend, record source locations, and build a dependency graph. Classify each function as convertible, dependent on an adapter, or blocked. Prefer deterministic translation rules. Use a model to suggest mappings for ambiguous cases and explain remaining gaps.
3. Model semantics explicitly. PHP arrays preserve key order and can coerce keys. Missing keys and null values differ. The string "0" is false in PHP. Python integers can grow beyond 64 bits. JavaScript numbers can lose integer precision. Preserve behavior, provide a compatibility helper or report a blocker. Never silently choose a different meaning.
4. Run original and converted functions on the same inputs inside separate isolated environments. Compare output values and types, exceptions, warnings and observable effects against fixtures. Freeze time and randomness. Keep independent requirements tests because the old implementation can contain bugs.
5. Produce a per-function report with test evidence, remaining runtime dependencies, performance, and unresolved security findings. Separate intentional bug fixes from compatibility changes. Keep the original available for rollback.
6. Switch one route at a time. Compare read-only results in parallel before serving traffic. Use fixtures for writes. Remove the old runtime only when the dependency report is clear.

### Evidence and importer milestones

The [0.4.0 PHP importer](docs/language/migration.md) accepts one typed integer function with one return expression. It prints editable Blasto and never runs the input. The [migration check](examples/migration/) compares the PHP implementation, automatically imported native and WASI builds, and handwritten native and WASI builds against an independent formula. All five passed 606 cases. This evidence covers one calculation with bounded inputs. Larger migrations need the checks below.

| Milestone | Deliverable | Acceptance check |
| --- | --- | --- |
| Classify | A PHP parser reports supported typed, side-effect-free integer functions with file and line information. | Reject dynamic calls, unsupported coercions, overflow uncertainty and missing input bounds. Leave original files untouched. |
| Translate | Generate an editable `.blasto` module from the PHP syntax tree. Record PHP version, strict typing, platform, preconditions and every runtime dependency. | Generate the pricing function without a hand-written replacement. Run the 606 cases, additional unseen generated cases and invalid inputs. Preserve each specified result or error. |
| Integrate | Compare one read-only PHP route against a typed Blasto binding on sanitized fixtures. | Report differences in values, types, warnings and observable side effects. Exercise rollback without duplicating writes. |
| Expand | Finish the PHP milestones first. Then evaluate TypeScript, annotated Python, Java and C# independently. Prefer existing Rust libraries through bindings. | Report per-language coverage by function, encountered blockers and how much code still requires the original runtime. Never infer full application compatibility from one fixture suite. |

A model may propose missing annotations and compatibility helpers for human review. Keep mechanically translated code, model suggestions and intentional behavior changes distinguishable in the report.

Proposed additional migration commands

```sh
blasto import php ./app --report
blasto convert php ./app/src/Pricing.php --out ./converted
blasto compare ./app/src/Pricing.php ./converted --fixtures ./cases
blasto build ./converted --native-only
```

The last command should fail if a legacy interpreter or managed runtime is still required. It should also list linked native libraries. For the first milestone, take 20 PHP functions, include intentionally unsupported constructs, and require either a verified conversion against the fixture suite or a precise diagnostic. Track coverage separately so rejecting everything cannot count as success. Aim to convert at least 15 of the 20 chosen functions, including the discount example. Expand coverage based on observed failures.

## 9. Security guarantees and limits

**Browser demos.** The website runner permits three prebuilt modules. It embeds each program in a separate worker at build time, checks the embedded bytes against the build manifest, runs one worker at a time and grants a fixed 4 MiB memory plus a limited WASI interface. The worker cannot connect to the network. Test mismatched bytes, oversized inputs and output, timeouts, recovery and the deployed security headers. Keep arbitrary user-provided binaries outside this trust boundary.

Treat inputs, converted code, third-party packages, model replies and generated programs as untrusted. Protect application data, credentials, the build environment and deployment authority. Memory safety is one layer. Authorization mistakes, compromised dependencies, resource exhaustion and incorrect business rules remain possible.

| Planned control | Acceptance test |
| --- | --- |
| Safe core with checked access, ownership and explicit arithmetic | Invalid borrows fail compilation. Out-of-range input produces a controlled error or trap. |
| Deny external effects by default and require narrow capabilities | A pricing function cannot read environment variables, browse files, open a socket or call a model. |
| Locked dependencies and isolated builds | A modified dependency fails hash verification. Package install scripts cannot access credentials. Record provenance and a software bill of materials. |
| Resource isolation | Generated code runs in a worker with enforced CPU, memory, file, output and time limits. A stalled worker can be terminated without losing the serving process. |
| Repair isolation and signed releases | A model cannot approve a dependency, change security policy, sign a build or deploy its own patch. Production accepts only verified release artifacts. |

Use maintained libraries for TLS, authentication and cryptography. Keep signing keys outside the compiler and model environment. Compile-time effect checks rely on trusted implementations and adapters. Enforce policy separately at runtime through restricted workers and host controls. For high-risk converted code, consider a WebAssembly sandbox with explicitly provided host functions and resource limits. A sandbox cannot protect data the host deliberately grants to the program.

### Web safety checks

**Source preview after 0.5.0.** [Generated routes](docs/language/web.md) take unsigned numbers and return JSON. OpenAPI lists these GET routes as public. Use `--expect-get` to stop a build when the set of public paths changes. This optional check does not enforce access to records. The compiler rejects unsupported host calls. A separate host or proxy needs its own access rules.

Test these requirements with local examples on each supported target. Check that unsupported calls fail to compile. Before adding a capability, test both allowed and denied uses. Require explicit review for any way to bypass parameter binding or output escaping.

| Risk | Current limit | Acceptance test for the language and its hosts |
| --- | --- | --- |
| SQL injection | Blasto handlers have no database API. | Require typed queries with bound parameters. A name containing a quote stays one value and never changes the query. |
| Cross-site scripting (XSS) | [HTML templates](docs/language/syntax.md#html-templates) escape visible text. Ordinary strings can still contain markup. | Escape values for their output context. Show a name containing angle brackets as text. Reject placeholders in attributes, scripts and styles. |
| Command injection | Handlers cannot start programs. | Keep shells unavailable. If a tool is allowed, choose a fixed program and pass validated arguments separately. A name with spaces and an ampersand stays one argument. |
| Insecure deserialization | [Typed JSON](docs/language/syntax.md#read-one-ticket-from-json) checks record fields. Routes do not read JSON bodies. | Decode data only. Reject missing, extra or repeated fields, wrong types and oversized bodies before calling a handler. |
| Broken access control | Anyone who can reach a route can call it. | Fail the build if a route lacks an access declaration. Mark public routes explicitly. Let a buyer read their own receipt. Deny a second buyer and a signed-out visitor. |
| Cross-site request forgery (CSRF) | Routes have no writes or cookie-based sign-in. | Keep GET read-only. For writes using cookies, require a trusted origin and a valid token tied to the session. If either check fails, data must stay unchanged. |
| Session hijacking | Blasto manages no login sessions. | Require HTTPS and set `Secure`, `HttpOnly` and `SameSite` on session cookies. Change the session ID on login and privilege changes. Reject old IDs, including after expiry or logout. |
| Server-side request forgery (SSRF) | Handlers have no outbound HTTP client. | Check [allowed destinations](#one-httpget-across-targets) and resolved addresses on each connection and redirect. Block local and private addresses by default. Verify a redirect outside the allowed list sends no request there. |
| Security misconfiguration | The native server listens on `127.0.0.1` only. Hosts can override headers. | Check the local default. Verify JSON type, `nosniff`, `no-store`, Content Security Policy and `no-referrer` on successful and failed application responses through native HTTP, CGI and Worker hosts. |
| Outdated dependencies | Cargo lockfiles pin versions. A pinned version can still have a known flaw. | Check direct and indirect versions against advisories. Flag a known affected version in a test lockfile. Review the update and rerun the affected builds and tests. |

### Revised implementation order

Add security controls at each phase. Define the trust model and build isolation in phase 0. Include the PHP parser and pure-function comparison harness alongside phases 1 and 2. Use the first converted PHP function for the phase 3 web demo. Add package bridges in phase 4. Expand to other language frontends after the PHP acceptance suite passes. Keep each language's semantic tests independent of the shared compiler backend.

## 10. Deploy one web application across hosts

**Available in this checkout.** The [web example](examples/web.blasto) implements two local GET routes. `blasto serve` builds and starts a host executable. `blasto build --emit=server` saves it separately. The compiler parses the declared query types and an optional maximum. It generates calls to the same helpers used in native and WASI tests. [HTTP tests](tests/serve.mjs) exercise 606 prices, invalid queries, concurrent requests and arithmetic failure recovery.

**Shared hosting in 0.5.0.** Build a [CGI program](examples/browser/cgi/) with `--emit=cgi`. It reads the request method, path and query from the web server and exits after one JSON response. It uses the same typed route checks as the standalone server. Test on a real shared hosting plan before claiming cPanel compatibility. Record which hosts allow native programs, which forward path information and which operating systems and libraries the upload must match.

The [Worker compiler](src/worker.rs) reads the same parsed routes as the native server. It emits a WASI module with all handlers, JSON route metadata, an ES module and local Wrangler configuration. It accepts a typed `main` anywhere in the file and routes each request to the chosen helper. The greeting, 606 prices and invalid requests passed with Node and local Wrangler. Five [sample carts](examples/migration/) agreed across PHP, native CLI, WASI CLI, native HTTP and local Wrangler. Hosted deployment, production limits and performance measurements remain open.

**Source preview after 0.5.0.** Hyper handles HTTP/1 on 127.0.0.1. The [native server](docs/language/web.md#run-requests-in-parallel) defaults to one Tokio event loop. With `--threads 2` through `--threads 64`, Tokio schedules connections across that many workers. Each handler runs synchronously. All workers share the limit of 64 active connections. The five-second I/O timeout cannot interrupt a running calculation. Live hotfix trials require one server thread. Before public use, add CPU isolation, observability, configurable listeners and shutdown handling. Benchmark through a proxy before making throughput claims.

**Proposed richer web API.** Put the HTTP handler in the application. Put the listener, event loop, host APIs and shutdown logic in a target adapter. A portable web module exports a handler and declares the capabilities it needs. It never binds a port itself. The same module can serve a route behind Apache, behind Nginx or inside a Cloudflare Worker.

```text
@GET("/price")
function price(q: PriceQuery): HttpResponse {
    if (q.pct > 100) { return status(400); }
    return json({ cents: due(q.cents, q.pct) });
}
```

Generate request parsing and response serialization from the types. Define query fields as decimal unsigned integers, reject missing, repeated or out-of-range fields, and return a consistent 400 response. Add a second route with a delayed test HTTP dependency to prove the async implementation yields while waiting. Use the same fixtures on every server host.

### Build outputs

Blasto is a general-purpose language. The goal is to share a program’s logic across environments, building separately for each target. The [deployment goals](GOALS.md#one-codebase-optimized-for-each-target) distinguish working examples from proposed targets.

| Deployment | Proposed output | Who runs it |
| --- | --- | --- |
| Command line (CLI) | Native executable for the target OS and processor | A terminal, a script or a scheduled job |
| Embedded device (planned) | A small firmware image for one supported board | A microcontroller with no operating system |
| Desktop | Native executable or library for Windows, macOS and Linux with a stable C interface | A CLI, a native UI toolkit or an existing desktop application |
| iOS | Ahead-of-time compiled library in an XCFramework for devices and simulators | An app built in Xcode with a Swift or Objective-C interface |
| Android | Native library per supported Android ABI, packaged with JNI bindings | A Kotlin or Java app built with the Android SDK and NDK |
| Linux server | Native executable with a built-in HTTP adapter | An ordinary process under systemd, Docker or another supervisor |
| Docker | Multi-platform OCI image for linux/amd64 and linux/arm64 | Docker, Compose or Kubernetes selects the matching image |
| Apache or Nginx | Native HTTP service plus an example reverse proxy configuration | The proxy handles public ports and TLS. Blasto serves an internal endpoint. |
| Cloudflare Workers | Precompiled WebAssembly, an ES module exporting fetch, and Wrangler configuration | Cloudflare dispatches requests and provides Fetch and service bindings |
| Browser | WebAssembly and JS bindings for functions, promises and host APIs | Browser main thread or a Web Worker for CPU-heavy logic |
| WASI | Separate command-line Wasm module for a declared WASI version | A compatible runtime such as Wasmtime |
| Assembly | Target-specific assembly listing for the generated module | A developer inspects it or uses the target assembler and linker |

A Docker image is a packaging choice. The Workers profile is an event-driven WebAssembly build with its own host imports. It does not load the Docker image. A browser module, a WASI executable and a Worker can share core logic, but their host interfaces differ.

### Shared application logic on desktop, mobile and the web

Use the same pricing module and test fixtures on every host. Keep UI rendering, lifecycle events, storage, network reachability and credentials in host adapters. Support offline computation from versioned local data. Revalidate stale quotes on the server before charging a customer. Batch calls across language boundaries. Define ownership, error reporting, cancellation and buffer lifetimes in every binding. Compile mobile code ahead of time and ship updates through the platform’s signing and distribution process.

Test the same workload on physical phones and desktop hardware, in a browser and on a deployed Worker. Include startup time, memory and time spent crossing the host boundary. Record battery use and UI responsiveness on mobile. Report native, WebAssembly and end-to-end measurements separately. Claim target support only after a packaged application passes the fixtures on that host.

### Concurrency is a separate choice

**Source preview after 0.5.0.** Native command-line programs use one application thread by default. For independent list items, `values.parallelMap(n => n * 2, 2)` uses up to two workers and preserves input order. Use a literal worker count from 2 to 8. You cannot nest parallel maps or use them in servers, CGI or WebAssembly. Compare results with `map` before measuring any speed difference.

Browsers and Cloudflare Workers schedule calls to WebAssembly. Each call is synchronous. Blasto has no user-facing `async` or `await` syntax. The modes below describe proposed capabilities. The CLI does not accept `--mode`.

| Proposed mode | Where to use it | Behavior |
| --- | --- | --- |
| sync | CLI tools and deterministic jobs | One application thread, no async executor. Reject reachable async operations. |
| async-local | Single-threaded servers, browsers and Workers | One executor thread or host event loop. Requests overlap while waiting for I/O. |
| async-pool | Native services | Bounded number of executor threads with asynchronous I/O. Tasks crossing threads must hold thread-safe values. |
| parallel | Native CPU-intensive functions | Explicit bounded parallel operations on independent data, usable from synchronous or asynchronous native code. |

Single-threaded means one thread for application work. A host or external library may have internal threads. For strict single-threaded execution, exclude libraries that spawn threads and reject parallel operations. In async-local mode prohibit blocking library calls on the event loop. On native pool builds, isolate blocking calls in a bounded worker pool. Put limits on queued tasks, in-flight requests and buffered bytes. Propagate deadlines, cancellation and backpressure. Use a common CPU budget for executor and compute pools to avoid oversubscription in containers.

For a future Workers adapter, try async-local with a wasm32-unknown-unknown module. Scale through independent invocations and host-managed isolates. Keep per-request state separate and store durable state outside the isolate. Use Fetch for outbound HTTP and explicit bindings for optional services such as D1, R2, KV and Durable Objects. Generate the JavaScript glue for async results and streaming bodies. Package the compiled Wasm module as a build artifact. Check current platform limits for startup, bundle size, CPU and memory during release. No native libcurl, local daemon, shared-memory thread pool or persistent local disk dependency belongs in the portable Worker handler.

The [browser example](examples/browser/) keeps a short seating calculation on the calling thread. Test the generated interface against native results and confirm that changing the count works offline. Keep prices and permission checks on the server. For heavier browser work, use a Web Worker to keep heavy computations off the UI thread. Make shared-memory Wasm threads a later opt-in profile requiring appropriate browser support and cross-origin isolation. Cloudflare Workers and browser Web Workers have different APIs.

### Proposed command examples

```sh
blasto run --mode=sync
blasto serve --mode=async-local --listen=127.0.0.1:3000
blasto serve --mode=async-pool --threads=4 --listen=127.0.0.1:3000
blasto package docker --platform=linux/amd64,linux/arm64
blasto build --target=cloudflare-workers
blasto build --target=browser
```

### Check assembly for three Linux targets

The [assembly check](tests/assembly.py) for 0.5.0 uses the regular source compiler. On x86-64 Linux with Rust 1.88.0, [run the cart from assembly](docs/language/cli.md#run-the-cart-from-assembly). To also check the output for two other processors, use these commands.

```sh
rustup target add wasm32-wasip1 aarch64-unknown-linux-gnu riscv64gc-unknown-linux-gnu
python3 tests/assembly.py --blasto target/release/blasto --cross
```

- On x86-64, emit assembly, assemble it into an object and link an executable. Compare both programs with normal native and WASI builds. Include invalid inputs and check the exit status.
- For ARM64 and 64-bit RISC-V, use `--target aarch64-unknown-linux-gnu` or `--target riscv64gc-unknown-linux-gnu` with `--emit=asm` on the cart. Check for an entry point and a marker of the selected architecture. Assembling, linking and executing these two listings remain separate acceptance tests.

### Docker multi-architecture builds

The public `blastoinc/blasto:0.7.0` tag points to separate Linux amd64 and arm64 compiler images for TypeScript-style programs. Docker selects one by OS and architecture. Each contains its own Rust toolchain and linker. A Linux image on a Mac still builds a Linux executable.

The [multi-stage example](examples/docker/) builds the compiler from this checkout inside a pinned Rust image and copies the program into a non-root Debian runtime. Build and execute both variants on matching native CI hosts with a read-only filesystem and networking disabled. Verify each architecture before publishing a compiler release. For a user application, use Buildx with both platforms, then inspect the shared image index and run the same fixtures on each host. Track startup, memory and image size separately from compiler throughput. Add a new platform only when the toolchain, native dependencies and runtime all pass.

### Native deployment details

For Docker, generate a multi-stage Dockerfile with a pinned builder, minimal non-root runtime, the required shared libraries and CA certificates, and an executable entry point that receives SIGTERM. Bind to 0.0.0.0 inside the container, read PORT, log to stdout/stderr, expose readiness and liveness routes, and drain active requests on shutdown. When a host proxy is the only consumer, publish the port on loopback, for example with `-p 127.0.0.1:3000:3000`. When both processes run in Compose, use a private network and the service DNS name in the proxy configuration.

For a server you control, start with a reverse proxy. The [Apache and Nginx examples](examples/browser/proxy/) serve the page and WebAssembly files directly and send only `/quote` to the standalone Blasto process on loopback. This keeps the same executable usable with either server. Use [the hosting checks](examples/browser/test-hosting.py) to compare the CGI and proxy responses and ensure the server code stays outside the public directory. Measure response times and resource usage before adding more ways to run the same program.

Configure TLS, trusted proxy addresses, header sanitization, timeouts and body limits for each installation. Ignore forwarded identity headers from untrusted senders. Add dedicated tests for streaming responses and upgrades before advertising SSE or WebSocket support. A FastCGI adapter can follow if hosting providers require it.

### Processor coverage

A target includes an instruction set, OS, ABI and enabled CPU features. Use the Rust toolchain's LLVM backends initially. Track assembly emission, object generation, linking and tested execution as separate support levels. Building a fully linked executable may require a target standard library, linker, sysroot and compatible versions of every native dependency. An assembly listing alone proves none of those runtime requirements.

Start with Linux x86-64 and ARM64. Add RISC-V 64 as the first portability check. Expand to Windows and macOS with platform-specific CI. For microcontrollers, plan a separate freestanding subset with explicit startup, memory layout and device support. Default distributed builds to a portable CPU baseline within each architecture. Reserve host-specific tuning for known hardware. WebAssembly provides a fallback where a suitable runtime exists. A new instruction set without a supported backend still needs a compiler port.

**First embedded test (planned).** Start with a temperature warning light. Check that it stays off at 29°C and turns on at 30°C and 31°C. Run the same function on the command line and on one named microcontroller. Record the board, boot steps, flash use and peak RAM. Check the output pin after a cold boot without a computer attached. Reject unsupported file or network calls at build time. List the board as supported only after those checks pass on hardware.

### Release tests

1. Run the price route on native Linux, both Docker architectures, through Apache and Nginx, and under Wrangler locally. Confirm concurrent requests, outbound HTTPS, streaming, cancellation and request isolation on a staging Worker before claiming hosted compatibility. Verify identical status codes and JSON for valid and invalid requests, including the rounding and overflow cases.
2. Compare the browser and WASI versions of the pure function with the same fixture corpus. Test native assembly generation separately from cross-linking and execution on hardware or emulation.
3. Demonstrate two concurrent requests completing around a controlled I/O wait on one executor thread. Measure CPU parallelism separately on multiple cores. Test queue saturation, cancellation, clean shutdown and slow clients.
4. Reject a Worker build that requires a native-only package or OS threads. Report the exact dependency chain and a supported alternative. Never silently replace required parallel execution with serial work.
5. Verify the final image runs as a non-root user, respects CPU limits and drains requests on SIGTERM. Test that only authorized proxies can supply client identity information.

### Roadmap integration

In phase 0 define a target capability matrix. In phase 1 emit native assembly and compile a pure function to Wasm. During phase 3 ship async-local, the native HTTP adapter, reverse proxy examples, Docker packaging and the Workers prototype. Add async-pool and CPU parallelism with ownership tests in phase 5. Expand the support matrix only as each target passes the release tests.

### Implementation references

- [Rust platform support](https://doc.rust-lang.org/rustc/platform-support.html)
- [Cloudflare Workers WebAssembly](https://developers.cloudflare.com/workers/runtime-apis/webassembly/) and [platform limits](https://developers.cloudflare.com/workers/platform/limits/)
- [Docker multi-platform builds](https://docs.docker.com/build/building/multi-platform/)
- [Apache reverse proxy guide](https://httpd.apache.org/docs/2.4/howto/reverse_proxy.html) and [Nginx proxy module](https://nginx.org/en/docs/http/ngx_http_proxy_module.html)

## 11. Installation and package manager rollout

**Use Blasto 0.5.0 for this grammar.** Start from the root of this checkout with Rust 1.88 or newer, Cargo and a [host linker](README.md#install-from-source). The following commands keep the compiler in this checkout.

```sh
cargo build --release --locked
target/release/blasto doctor
target/release/blasto new hello
cd hello
../target/release/blasto check
../target/release/blasto build
../target/release/blasto run
```

The last command prints `Hello, Blasto!`. The filename still ends in `.blasto`. [Blasto 0.5.0](https://github.com/blastoinc/blasto/releases/tag/v0.5.0) introduced this syntax. Rehearse each new release on a reviewed commit. Verify signed downloads, registry installs and the Homebrew formula independently. Check WinGet separately. The first submission was closed without a merge on December 22. See [the packaging tools](packaging/) and [the download guide](README.md#get-blasto).

**Single-file execution since 0.2.1.** `blasto main.blasto` is shorthand for `blasto run main.blasto`. Both accept `--release` and use the same diagnostics and exit codes. Keep `blasto run` for projects with a default `src/main.blasto`.

### Two installation options for developers

Keep the normal CLI small for users with a working Rust toolchain. Offer a separate [SDK](packaging/sdk/) for clean machines and offline agents. Its first target is x86-64 Linux with glibc for the compiler. Programs target Linux musl or WASI Preview 1. Bundle a pinned compiler and linker with the target libraries and precompiled HTTP dependencies. Distribute licenses, lockfiles and checksums alongside each kit. The [manual SDK workflow](.github/workflows/sdk.yml) verifies the extracted tools with an empty PATH before uploading a preview artifact. This is separate from registry releases.

The server executable includes the HTTP stack in either installation. [Go’s standard HTTP package](https://pkg.go.dev/net/http) and [Deno's compile command](https://docs.deno.com/runtime/reference/cli/compile/) show different ways to deliver one runnable file. [Zig's toolchain](https://ziglang.org/learn/overview/) is a useful reference for an integrated build environment. Measure download size, first build time and cold offline success for agents. Compare with the thin CLI, then test macOS and Windows separately, including platform SDK redistribution rights.

### Distribution priorities

| Priority | Channel | Next step |
| --- | --- | --- |
| 1 | [Homebrew](packaging/homebrew/) | Use `brew tap blastoinc/tap https://github.com/blastoinc/blasto.git` to add the project tap, then `brew install blastoinc/tap/blasto`. This repository hosts the formula with a pinned source archive. Build with Cargo's lockfile. Switch to checksum-verified native archives once each platform passes release tests. |
| 1 | [Native downloads](packaging/release/) | Publish versioned archives and SHA-256 checksums for Linux x64 with glibc, Apple Silicon macOS and Windows x64. A published GitHub release [signs all three platforms](docs/CODE_SIGNING.md): Developer ID and notarization on Mac, GPG on Linux and Azure Artifact Signing on Windows. Next, finish the Mac and Linux credentials and run one signed rehearsal. Link verified downloads and prerequisites from the blasto.dev website on Cloudflare Workers Static Assets. |
| 2 | [npm](packaging/npm/) | The public `blasto` package bundles all three binaries. GitHub Actions uses npm trusted publishing with provenance. Verify the tarball offline before each release and wait for the registry checksum after upload. Later split out exact-version optional platform packages if the scope is available. Avoid install scripts and runtime downloads. |
| 2 | [crates.io](https://crates.io/crates/blasto) | Install the released compiler with `cargo install blasto --locked`. Use the [manual workflow](.github/workflows/crates.yml) for future approved releases. |
| 2 | [Direct MSI and WinGet](packaging/windows/) | Use the independent [individual Azure signing profile](packaging/windows/SIGNING.md) to sign and timestamp the executable and x64 installer. [Test a single EXE signature](packaging/windows/SIGNING.md#test-one-signature-without-making-a-release) on reviewed `main` without uploading signed files. The [0.5.0 release](https://github.com/blastoinc/blasto/releases/tag/v0.5.0) includes the signed MSI and a ZIP containing the signed compiler. Validate each WinGet submission against those public bytes. Check Microsoft’s catalog before recommending a WinGet command. |
| 2 | [Docker Hub](https://hub.docker.com/r/blastoinc/blasto) | The public [compiler image](README.md#run-with-docker) includes Rust and the linker on Linux amd64 and arm64. Test both architectures and anonymous pulls on each release. Keep future [application images](#native-deployment-details) minimal. |
| 3 | Additional registries | Consider Scoop for Windows and Linux distribution packages as demand grows. |

### Coordinated releases

All changes go through a [reviewed pull request](AGENTS.md#use-a-pull-request-for-every-change). Check the latest commit, resolve every review concern and wait for passing builds before merging. A Homebrew formula update goes through its own PR before the tap changes.

The [Release Blasto workflow](.github/workflows/release.yml) accepts the version from Cargo and a single destination or all destinations. The default is a rehearsal. The [release guide](packaging/release/README.md) covers authentication, signed Windows downloads, independent registry checks, the project Homebrew tap, WinGet review and deployment of blasto.dev. The `windows` channel prepares only the Windows installer, ZIP and checksums on GitHub. Release builds for `github`, `npm`, `all` and `windows` require [signing](docs/CODE_SIGNING.md). The run stops if a credential is missing. A version tag fails closed and does not ship unsigned files. Keep signing and WinGet owner-initiated on `main`. Preserve the environment’s branch restriction and Azure identity without requiring a second click. It consumes the version tag, so choose `github` instead when that tag must include the other native archives. WinGet still requires its own submission and review. Keep Homebrew Core submission separate until the project qualifies.

### Release checks

Run the hello workflow above after a clean install through each channel, replacing only the Cargo install step. Verify the CLI version, PATH, upgrade and removal on each supported host. Run `brew test`, check npm with install scripts disabled and with the platform package missing, and exercise MSI repair and uninstall on a disposable Windows runner. Confirm a missing toolchain produces actionable instructions. Advertise each install command only after it works from the public source.
