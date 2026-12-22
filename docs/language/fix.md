# Fix a shopping cart with AI

Three items cost $5 each. The shopping cart says **$8**. It added the price and the number of items. Our test says the total should be **$15**.

In Blasto 0.5.0, one command can find that mistake, ask a local or hosted model for a change and test the answer. You decide whether Blasto can save it.

## Try it without installing a model

Use the [source checkout](https://github.com/blastoinc/blasto) with Rust 1.88+, Cargo, a native linker and Node.js 22+. Run these commands from the project folder.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
target/release/blasto fix examples/cart.blasto --reply examples/repair/cart-reply.json
```

The last command uses a saved AI suggestion. It runs offline. Look for this change in the output.

```diff
- price + quantity
+ price * quantity
```

Blasto checks the new calculation with three carts, including an empty one. All three pass on your computer and in WebAssembly. The original file still contains the bug so you can try the next step.

Want to read the failed test before calling AI? Use [a separate proposal step](https://blasto.dev/docs/repair.md) for a trusted local model. Only `propose` asks for an idea. Use `replay` to check it.

## Use a hosted model

Want to use OpenAI, Anthropic or Google Gemini without running a model on your computer? Build the compiler and install the WebAssembly target as shown above. Node.js 22+ makes the API request and runs WebAssembly tests. You can skip Ollama.

- Choose one provider and set its API key in your terminal environment or secret manager. Never paste the key into your program, a command argument, GitHub or the demo site.
- Pick **one** command below. Replace `MODEL_ID` with an available model ID from that provider. Use a bare ID, without a path or URL.
- Check that you can share the example. **A request can cost money.** Your provider’s billing and data policies apply.

For OpenAI set `OPENAI_API_KEY` and choose a model that supports structured output through the Responses API.

```sh
target/release/blasto fix examples/cart.blasto --remote openai --model MODEL_ID
```

For Anthropic set `ANTHROPIC_API_KEY` and choose a Claude model with Messages API access.

```sh
target/release/blasto fix examples/cart.blasto --remote anthropic --model MODEL_ID
```

For Google set `GEMINI_API_KEY` and choose a Gemini model that supports JSON output.

```sh
target/release/blasto fix examples/cart.blasto --remote gemini --model MODEL_ID
```

The cart should cost $15. Blasto runs the tests first. A passing program makes no repair request. For a failure, it sends the selected function signature, its calculation and one failing example with the expected and actual results. A hosted repair needs a simple single-line calculation and a failing test that calls the helper directly with literal values. Review strings and test data for secrets before choosing a provider.

Blasto sends at most one request, with a 60-second timeout and a 2,048-token output limit. It never switches providers automatically. A timeout may still incur charges. Check the result before trying again. Hosted adapters have been tested with simulated replies. Compatibility can vary by model and account.

## Try an extra cart the model never sees

Four items at $5 each should cost $20. This example is in `examples/repair/cart.tests`, separate from the three tests in the program. Try it with the saved answer first.

```sh
target/release/blasto fix examples/cart.blasto --reply examples/repair/cart-reply.json --hidden-tests examples/repair/cart.tests --json
```

Look for `"tests":3` and `"hidden_tests":1`. You can add the same `--hidden-tests` option to a model command. Blasto keeps this file out of the request. It checks the answer locally on both targets before saving anything. Our example is public. Keep private cases outside the repository.

Use a UTF-8 file up to 16 KiB with direct tests of the selected helper. Each input and expected answer must be a literal. A malformed file returns `hidden_tests`. A failed extra check returns `hidden_regression` without revealing its values. If only the extra tests fail, Blasto leaves the program unchanged and makes no model call.

You can [save a test from two programs that disagree](https://blasto.dev/docs/#keep-the-example-as-a-test). Use `test --extra-tests` to see a failure with the file, line and answers. Keep that output private if needed. Reuse the same file with `fix --hidden-tests` to check a proposed change without showing the extra example to the model.

## Keep a rule during a fix

An empty cart should always cost $0. Add `test.each(0, 16, price => total(price, 0) === 0);` to a program with a `total` helper. See the [complete example](https://blasto.dev/docs/#test-a-rule-across-several-prices). The range checks prices from $0 through $15.

- Blasto runs each case on native and WebAssembly when checking a fix. If a case fails, the suggestion cannot be saved or turned into a draft PR. A passing suggestion still needs your review.
- A model can see a failing public example. To keep a rule local, put it in your `--hidden-tests` file. The public and private ranges together can create up to 256 cases. Only a failure in the program’s public tests can start a model request.
- A saved reply must match the exact source. Adding a rule to the program changes that revision. Keep the original cart example unchanged to try its saved reply.

## Check the cart with Rattle

A mug costs $5. Buy none and you owe $0. Buy one and you owe $5. Would those answers still make sense at every other price?

The [GitHub Action](https://github.com/blastoinc/blasto/actions/workflows/rattle.yml) uses AnTT, the proof checker from [Rattle](https://github.com/anthropics/rattle/tree/main/antt). It reads the calculation in [the Blasto cart](https://github.com/blastoinc/blasto/blob/main/examples/empty-cart.blasto) and the Rust code Blasto generates. In a math model, we prove the calculations agree, both cart rules hold and neither total gets too large if the price fits.

What if the compiler adds the numbers by mistake? We change the Rust calculation in a copy and check that the proof fails. If both copies use addition, they agree but both cart rules fail.

What if the total gets too large? The math model returns the exact total up to the limit and no answer above it. Trying to return zero instead fails a proof. Imagine a display that can show only one digit. Four $3 mugs cost $12. Showing just the last digit would charge $2. The model detects the extra digit and reports that the total is too large. We proved this check agrees with comparing the full price against the display limit.

How much room do we need to check the answer? For two one-digit numbers, the largest product is 9 times 9. That’s 81, so two digits always work. We proved the same idea in binary. A 64-bit calculation can hold the full product of two unsigned 32-bit numbers. Keeping only the last 32 bits too early could hide an overflow.

Can we tell before multiplying? With four mugs and a display that stops at $9, each mug can cost at most $2. At $3 each, the total no longer fits. We proved that checking the price this way gives the same answer as checking the total for 32-bit inputs in the model.

For the real program, we check that Blasto’s program matches a direct build of the Rust we inspected, byte for byte. We run the cart and 41 test cases on Linux and WebAssembly.

A compiler could work out the cost of an empty cart ahead of time. So we also run a copy where you type in the price and quantity. For two items, we try the highest price that works and the next price, where the program must report an overflow. For the Linux x86-64 copy, we also inspect the instructions that multiply the numbers. If the answer is too big, the program must jump to the error handler. Otherwise it prints the total. This checks one build. Proving the compiler works for every program is still a long-term goal. [See what the workflow checks](https://github.com/blastoinc/blasto/tree/main/verification/rattle) and the [long-term compiler goal](https://github.com/blastoinc/blasto/blob/main/verification/rattle/COMPILER.md).

## Fix a bug with a local model

Start [Ollama](https://ollama.com/) with a model you have installed locally. This example uses `qwen2.5-coder:7b`. Substitute your local model name if needed.

```sh
target/release/blasto fix examples/cart.blasto --model qwen2.5-coder:7b
```

- **Blasto** runs the tests first. If they all pass, it stops here.
- **The model** gets the function signature, its final calculation and the first failing test with the actual and expected answers. It gets one chance to suggest a replacement calculation. If it returns the same function signature and one `return` statement, Blasto can extract just the calculation. Changing the signature or adding statements is rejected. [Saved replies](https://blasto.dev/docs/repair.md) still use a bare expression.
- **Blasto** checks that the change fits the function and runs every original test again on both targets. It rejects edits to tests, unrelated code and suggestions that fail a check.

### Use an open model with llama.cpp

Start a local [llama.cpp](https://github.com/ggml-org/llama.cpp) server with an instruction model. The name after `--model` must match the server’s model name or alias. This example uses the OpenAI-compatible interface on your computer. It sends one request to the local server.

```sh
target/release/blasto fix examples/cart.blasto --provider openai --model qwen2.5-coder-1.5b-instruct --port 18437
```

Blasto gives the local model one example of how to answer. It rejects malformed replies and tests the suggestion on a copy. Leave off `--apply` to keep the original file. The [small-model experiment](https://github.com/blastoinc/blasto/tree/main/benchmarks/open-model) gives the server settings and separate results for writing whole programs.

## Save a verified change

Add `--apply` to allow Blasto to save a passing change. Running the model again can produce a different suggestion. To save the exact example above, use the saved reply.

```sh
target/release/blasto fix examples/cart.blasto --reply examples/repair/cart-reply.json --apply
target/release/blasto run examples/cart.blasto
```

The program now prints `15`. Blasto saves an independent copy of the original in `examples/cart.blasto.bak`. Blasto refuses to overwrite an existing backup. Review the change and add tests for cases that matter to you. Passing three tests cannot guarantee a correct answer for every cart.

## Find a missing test

Use Rust 1.88+ and Node.js 22+. The [ticket example](https://github.com/blastoinc/blasto/blob/main/examples/tickets.blasto) checks two groups. Both include staff. What if two guests arrive without staff?

```sh
cargo build --release --locked
target/release/blasto test examples/tickets.blasto --coverage --json
target/release/blasto suggest-tests examples/tickets.blasto --function seats --json
```

The tests called `seats` twice. Choose a helper that uses only integers, strings or booleans for inputs and output. The last command prints a request. Neither command contacts a model. If your request has the same `id` and `rev` as the reply below, save this reply as `inputs.json`. A different revision means the file has different contents. Check the file and prepare a fresh reply for that version.

```json
{"id":"seats.inputs","rev":"67a279780eed29919c6cf19d2a94986a3f02ccf4613ee293c83c47609d18db89","inputs":["2, 0"]}
```

```sh
target/release/blasto suggest-tests examples/tickets.blasto --function seats --reply inputs.json
```

Look for `test(seats(2, 0) === ?);`. The question mark leaves the answer to you. Each guest needs one seat, so add `test(seats(2, 0) === 2);` to your own copy and run the tests again. Blasto never runs your program or saves a test during `suggest-tests`.

To ask a local Ollama model for ideas instead, use `--model` with a model you have installed.

```sh
target/release/blasto suggest-tests examples/tickets.blasto --function seats --model qwen2.5-coder:7b
```

The same local and hosted provider options as `fix` are available. Only the function signature goes to the model, including parameter names and types. Comments, function bodies and tests stay local. A hosted call uses `--remote` or [a saved hosted model](https://blasto.dev/docs/connect.md) with `--configured`. Either may cost money.

## Open a draft from your computer

The [connection guide](https://blasto.dev/docs/connect.md) shows when to use `--pr` or `--auto-pr OWNER/REPO`. The first asks before opening a draft. The second needs a reproducible math crash and permission to try once. In both cases, the model request comes before any prompt to open a draft.

## Test suggestions for agents

- Select one value-returning helper with parameters. The JSON request contains `schema` 1, `id`, `rev` and `signature`. The revision is the SHA-256 of the exact source bytes. After an edit, request new suggestions.
- A saved reply contains only `id`, `rev` and `inputs`. Supply one to four strings of comma-separated literals in parameter order. Blasto checks argument types and ranges. It drops duplicates and inputs already used in direct tests.
- With a reply or model, `--json` returns `ok`, `schema`, `id`, `rev`, `suggestions`, `model_called` and `applied` set to false. Each suggestion is an unfinished test. Choose the expected answer from the requirements. Never use the program’s current output as the answer.
- Check `scope` for a wrong helper, `stale` for changed source, `reply` for malformed saved data, `inputs` for invalid arguments and `no_new_inputs` for repeats.

## Check a browser failure

**Example from the repository.** The tour booking page shows three seats for three paying guests and a guide. The guide rides free but needs a seat, so your browser test expects four. The program’s own test covers two guests traveling without a guide. It passes even when the calculation ignores staff.

The [browser repair example](https://github.com/blastoinc/blasto/tree/main/examples/browser-repair) takes the counts from a Selenium or Playwright test and adds the failing case to a copy of the program. Keep page contents, addresses and logs out of the report.

Both native and WebAssembly builds must give the same wrong answer. The example checks a saved reply offline and writes a separate candidate. Only choosing `--model` requests a new suggestion. Review the change and run the original browser test against the candidate. Your source and tests stay in place.

## For agents

When more than one helper returns a value, select one with `--function total`. Add `--json` for machine-readable results. A successful run reports `status`, `model_called` and `applied`. Use [offline replay](https://blasto.dev/docs/repair.md) for the exact reply format or [generation](https://blasto.dev/docs/generation.md) to fill a missing calculation.

The default server is Ollama on `127.0.0.1:11434`. For a local OpenAI-compatible server use `--provider openai` with `--model`. Its default port is `1234`. Use `--port` to change either port. Both local options connect to loopback. For hosted access use `--remote` or explicitly select your saved hosted choice with `--configured`. Check whether your server forwards prompts before using private code. By default tests run compiled code on your computer. Use trusted programs and tools. The [Linux x64 SDK](https://blasto.dev/docs/sdk.md) adds `--isolate` for saved replies. This checks the proposal in Docker without contacting a model or saving any changes.

When a model returns a whole function in `replace`, Blasto can keep just the expression from `return expression;`. The signature must match exactly. Extra statements, a changed signature or new tests are rejected. A [saved reply](https://blasto.dev/docs/repair.md) still needs the expression alone. Blasto never runs a reply as JavaScript.

## Run example tests on GitHub

Only `blasto333` can start this workflow. It runs only on `main`.

- Open [Test Blasto examples](https://github.com/blastoinc/blasto/actions/workflows/repair.yml) and select **Run workflow**.
- For tests only, choose `examples (WORKS)` and leave **Try a fix** unchecked, the default.
- To try a repair, choose `cart-demo (BROKEN)` and check **Try a fix**. Keep `runner` and leave **Model ID** blank to use Qwen on GitHub’s standard Linux runner.
- Select **Run workflow** and open the results. For a verified fix, download **verified-repair** under **Artifacts**. The patch and report are public for seven days. Keep private data out of the examples.

Blasto skips the model on test-only runs and when all tests pass. Otherwise it asks for at most one suggestion for the first eligible failure. Extra tests stay out of the prompt. Blasto tests a copy on the runner as native code and WebAssembly (WASI). The model job has read-only access. It leaves the checkout unchanged.

The regular Linux build tests the working examples without a model. If an eligible calculation fails on `main`, the job summary links to the owner’s manual workflow. A real failure stays visible even if a suggested patch passes. Only the demo can turn an intentional failure into a passing run with a verified fix.

## Send a fix for review on GitHub

Only the owner can check **Try a fix**. It starts off. **Auto PR** starts on for a real failure in `examples`. Clear it for a patch only. With the defaults, the workflow just runs tests. A fresh job rechecks the same answer on both targets without asking the model again. A separate job can propose a single calculation on a new branch. Review the draft and wait for CI. Require human approval for sensitive changes, including payments, authentication and permissions. The workflow never merges or deploys a fix.

GitHub supplies the draft job’s token automatically. If GitHub blocks draft creation, check the job summary for a manual link. The [setup guide](https://github.com/blastoinc/blasto/blob/main/docs/GITHUB_ACTIONS.md) covers permissions and reviews. The deliberate `cart-demo` bug stays in place and cannot create a PR.

## Optional hosted models on GitHub

To configure model IDs and API keys together, run `python3 .github/Blasto-Models.py` from an up-to-date checkout on your own computer. The script suggests a model for each provider. It hides API keys as you type. Add `--check` to list missing settings without changing them.

Follow the [GitHub Actions setup guide](https://github.com/blastoinc/blasto/blob/main/docs/GITHUB_ACTIONS.md) to restrict the [blasto-models environment](https://github.com/blastoinc/blasto/settings/environments) to `main`. Save your provider’s API key as a secret. Never paste it into the workflow form.

- `anthropic` (Claude) uses secret `ANTHROPIC_API_KEY` and variable `ANTHROPIC_MODEL`.
- `openai` uses secret `OPENAI_API_KEY` and variable `OPENAI_MODEL`.
- `gemini` uses secret `GEMINI_API_KEY` and variable `GEMINI_MODEL`.

Leave **Model ID** blank to use the provider’s model variable. Enter an ID to override it for one run or if the variable is unset.

Check **Try a fix** only with explicit permission to send the relevant code and failing test to that provider and incur possible charges. The runner option uses the standard Linux runner for this public repository.
