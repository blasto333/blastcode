# The first spec for blasto.dev

**Draft for review.** A spec describes what people should be able to count on. We started with two parts of [this website](../). Each can change or be checked independently. The rest of the site is outside this draft.

[Full Blasto project](../../README.md) · [Three projects, one vision](../../GOALS.md) · [Homepage source](../home.blasto) · [Blasto Spec PR](https://github.com/blasto333/blasto/pull/137)

## What should a visitor be able to do?

Understand the three projects, try a real program without an account, see what gets checked and find the source to build it themselves. Keep the demos limited to reviewed programs. Let people watch the film on request, read it without sound and follow an example without sending their code to an AI service.

| Part of the site | How we check it today |
| --- | --- |
| Browser cart and greeting requests | Eight examples in the two draft specs below |
| Homepage, links, programs and examples | [Documentation tests](../test-docs.mjs) and browser checks |
| Video, keyboard controls and small screens | [Playback and layout review](../README.md) |
| Availability of the live service | Outside this offline draft |

## The cart runs in your browser

Open the [examples](https://blasto.dev/#examples), choose **cart.blasto** and press **Run**. Change the inputs and run again. The [cart rules](cart.json) use whole dollars, just like the form.

| Price | Quantity | Expected total |
| --- | --- | --- |
| $5 | 3 | $15 |
| $5 | 0 | $0 |
| $0 | 3 | $0 |
| $7 | 4 | $28 |

[The build test](../test-demos.mjs) runs the same prebuilt [cart program](../../examples/migration/cart.blasto) through the site's WebAssembly runner using a local worker. This checks the calculation. The form and its layout need separate browser checks.

## The server chooses the time

Try [the Cloudflare greeting](https://blasto.dev/cloudflare/). The [greeting rules](greeting.json) check how the [Worker](../edge.mjs) responds to each kind of request. Request numbers below identify fixed examples in [the local test](../test-edge.mjs).

| ID | Request to `/api/greeting` | Expected response |
| --- | --- | --- |
| 1 | Ask for a greeting with GET | 200, success |
| 2 | Try to set the hour with `?hour=12` | 400, invalid request |
| 3 | Send data with POST | 405, method unavailable |
| 4 | Ask for headers with HEAD | 405, method unavailable |

The draft checks response codes. The existing [greeting tests](../greeting.blasto) and Worker test separately check the greeting text. A passing build says nothing about live availability.

## Run either check offline

**Source preview after 0.5.0.** From the repository root, build the compiler and check both drafts together.

```sh
cargo build --release --locked
target/release/blasto spec check website/spec/cart.json --also website/spec/greeting.json
```

Both files are valid. All eight examples are skipped because the command has no measurements. [Try the two sample reports](../../spec/README.md#check-both-website-rules-together) to see all eight pass. Supply just the matching cart report and four greeting examples stay skipped (exit 2). Use the tests below to measure the programs yourself.

Follow the [site build guide](../README.md#build-the-demos-and-documentation) once. With the release compiler, WASI target and Node 24 ready, run either pair from the repository root.

```sh
node website/build-demos.mjs
node website/test-demos.mjs
```

```sh
node website/build-edge.mjs
node website/test-edge.mjs
```

Both pairs run in the existing website checks. The tests choose fixed inputs independently. The [comparison](check.mjs) requires the native [Blasto Spec checker](../../spec/). It checks a fresh report for each target, including IDs, inputs, units and answers. Neither draft chooses code, commands or network destinations.

To check only the files, use `target/release/blasto spec check website/spec/cart.json` or `target/release/blasto spec check website/spec/greeting.json`. Each should report four valid examples. The checker is built into the source preview after 0.5.0.

## What still needs review?

Keep the expected answers separate from the implementation. If the rules change, review the old and new decisions before updating the revision and tests. A passing test does not approve a change. The next candidate is the video player. Should leaving the film section always pause playback? That question is open.
