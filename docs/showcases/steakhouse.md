# One Table Left. Two Guests Tap Reserve.

Alder & Ember has one table left for 7:30. One guest taps **Reserve** on the website. Another taps in the mobile app. Then the phone loses its signal.

**If the guest taps again, how many reservations should the host see?**

<img src="../../website/public/vibe/dinner.jpg" width="230" alt="Sliced steak and a glass of red wine at a candlelit table">

**One.** The [first Blasto Vibe story](https://blasto.dev/blog/the-last-table/) follows a fictional high-end Wagyu steakhouse. A year of website and mobile updates should leave that answer unchanged.

## Try the rule today

Use Node 24 and Rust 1.88 with the `wasm32-wasip1` target installed. Run both exercises from the repository root.

```sh
cargo build --release --locked
node website/test-steakhouse.mjs
```

The [test](../../website/test-steakhouse.mjs) runs the [Blasto helper](../../website/steakhouse.blasto) as a native program and as WebAssembly with WASI. Blasto Spec compares both sets of results with the [three examples](../../website/spec/steakhouse.json).

| Requests for the last table | 0 | 1 | 2 |
| --- | ---: | ---: | ---: |
| Expected confirmations | 0 | 1 | 1 |

Expect `Blasto Spec checked 3 steakhouse examples on native and WASI.`

One call with two requests returns one. **Two separate calls with one request each would both return one.** The helper counts. It can’t store a reservation or settle a race between devices.

## See what each task needs

The [offline Blasto Vibe exercise](../../ai/README.md#review-an-apps-services) shows the whole sample or one stage at a time.

```sh
node ai/vibe.mjs steakhouse
node ai/vibe.mjs steakhouse develop
node ai/vibe.mjs steakhouse build
node ai/vibe.mjs steakhouse deploy
```

- **Develop** shows the Cloudflare menu preview and the group label **Menu preview**.
- **Build** suggests Codemagic. A handwritten reply prompts a question about an existing account. The sample lists no build connection or secret reference.
- **Deploy** shows the restaurant site on Cloudflare and the app label **Dining site**.

All entries are fictional. These commands print labels, never secret values. They contact no service or model and change no accounts.

## A possible first year

The [Blasto Vibe dashboard](../../PLAN.md#blasto-vibe) and the booking system below are proposals.

**Day two · The host’s rule.** Bring your own AI to suggest examples using invented requests. Ask the host what the second guest should see. Leave that decision with the host.

**Week one · The website.** A site on Cloudflare Workers could use the restaurant’s existing booking system as the single authority. If there’s no system yet, consider a booking API backed by Amazon RDS for PostgreSQL.

**Week three · The apps.** Codemagic could build Flutter apps for iOS and Android. Both apps and the website would call the same booking API. Each client would save one request ID per attempt and reuse it after a timeout.

**First Friday · The last table.** In PostgreSQL, a single update could claim the table only if it’s free. One changed row means success. Save the outcome under a unique guest and request ID pair in the same transaction. Reply only after it commits.

Try these cases locally with Playwright and Flutter integration tests. Repeat in GitHub Actions using synthetic data.

| Test | What must happen |
| --- | --- |
| Send two requests together. Test web against iOS, web against Android, then iOS against Android. | Exactly one party gets a confirmation. A fresh read of the booking system finds one reservation. |
| Drop the successful reply after commit. Retry the same request. | The guest receives the original confirmation number. The host still sees one booking. |
| Reuse that request ID for a different dinner time. | Reject the conflicting request. Leave both time slots unchanged. |

**Month 6 · Slow replies.** Use counts and timings from OpenTelemetry to make a repeatable test on a copy. Check the suggested fix with the same examples. Keep guest information out of the prompt. Require review before deployment.

**Month 12 · A new maintainer.** Share the source revision, rules, test results, open questions and recovery steps. Leave out guest records and credentials. On a private copy, replay the tests and roll back the app. Verify the confirmed booking survives. Live releases still need separate approval.
