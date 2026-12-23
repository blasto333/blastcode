# Run Blasto tests on GitHub

Use the workflow, compiler, examples and saved replies from the same commit. This checkout uses TypeScript-style Blasto. A reply made for an older source revision fails the revision check.

**Start without an API key.** In [Test Blasto examples](https://github.com/blastoinc/blasto/actions/workflows/repair.yml), select **Run workflow**. Pick the branch `main` and keep the defaults. Select **Run workflow** again.

Blasto checks five working examples on Linux and in WebAssembly. The summary shows how many tests passed. **Try a fix** starts unchecked. A test-only run never downloads a model or requests provider credentials.

| Choice | What to expect | Can it open a draft? |
| --- | --- | --- |
| `examples (WORKS)` | Five working examples. A failure here is unexpected. | Only for an eligible failure, after the owner selects **Try a fix**. |
| `cart-demo (BROKEN)` | A deliberately wrong cart total. Tests alone fail. A verified fix can pass. | Never. Download the patch to see the change. |

Only the `blasto333` account can run these jobs. GitHub may show the button to other users with write access. The workflow checks both the original actor and the user who requested a rerun. It skips other users, branches, tags and repositories. Normal PR checks still run independently.

## Verify the cart with Rattle

Open [Verify Blasto cart rules with Rattle](https://github.com/blastoinc/blasto/actions/workflows/rattle.yml). As the owner, choose **Run workflow**, select `main` and run it. There are no inputs, secrets or model settings to configure. The same check runs automatically after changes to the compiler, the cart, the WASI runner, the proof or its workflow reach protected `main`.

The summary reports the results of nineteen proofs about the [cart calculations](../verification/rattle/Cart.antt), checks on the compiled program and ten deliberate mistakes the proof checker must catch. Pull requests check the calculation, the proof file and the program on Linux and WebAssembly without starting AnTT. [The verification guide](../verification/rattle/) explains what a failure means.

## Test a coding assistant

[Choose a recipe](../benchmarks/open-model/RECIPES.md) for reading, writing, fixing bugs or training a small model. To check the examples alone, use **Check Blasto reading and file choices** with `controls`. On Mondays it checks the saved answers and 60 more inputs on Linux and WebAssembly. Choose seed `42` to repeat a set of extra inputs on demand. Pick `qwen15` manually to try one model on the runner without an API key. The [adapter recipe](../benchmarks/open-model/compact/ACTIONS.md#compare-writing-before-and-after-training) checks reading and writing on the same questions before and after training.

## From CI to a reviewed fix

Pull requests and pushes to `main` run the five examples as a separate step in the Linux build. That step checks native and WebAssembly results without a model. A failing pull request shows the failed checks. On `main`, a failed calculation in `seats`, `checkout` or `price` can also show a link to the owner’s manual workflow. The link sends no code or logs.

Open the link, check the commit and run `examples (WORKS)` on the current `main`. Select **Try a fix** to allow one model request. If the failure has already been fixed, Blasto skips the model. Use the regular build logs for compiler errors, platform disagreements and unrelated failures.

Standard GitHub-hosted runners are free for this public repository. The default Qwen option runs on the Linux runner. Hosted providers can charge per request. Publishing packages, signing Windows downloads and deploying the website remain separate choices.

## See a fix without a paid API

1. Select **Run workflow** on `main`.
2. Choose `cart-demo (BROKEN)` and check **Try a fix**.
3. Keep the provider set to `runner`. Leave **Model ID** blank.
4. Run the workflow and open its summary.

Three $5 items should cost $15. The demo adds the numbers and gets $8. Blasto asks Qwen for one suggestion on the GitHub runner. A useful answer multiplies the numbers. Blasto tests a temporary copy on both targets and checks another cart that the model never saw.

When the fix passes, open **Artifacts → verified-repair**. Read `suggestion.patch` to see the change and `report.json` to see the checks. The artifact is available to signed-in readers of this public repository for up to seven days. Keep examples public and never put credentials in the code or tests.

This uses [standard GitHub-hosted Linux runners for public repositories](https://docs.github.com/billing/concepts/product-billing/github-actions). The workflow downloads pinned copies of llama.cpp and Qwen2.5-Coder 1.5B from their public publishers and checks their hashes. No paid inference API, GitHub Models subscription or local model installation is needed. The [GitHub Models API](https://docs.github.com/en/github-models) has retired.

## Use the setup script

Use [Blasto-Models.py](../.github/Blasto-Models.py) on your own computer to set both model IDs and API keys. It requires Python 3.9+ and the [GitHub CLI](https://cli.github.com/). On a Mac, install a missing GitHub CLI with `brew install gh`. Use `gh auth login` if you have not signed in as `blasto333`.

From a current checkout of `main`, open a private terminal and run the following command.

```sh
python3 .github/Blasto-Models.py
```

- Answer `y` to create `blasto-models` if needed. The script sets the owner as reviewer and allows the `main` branch only. If GitHub allows administrators to bypass review, use the link it prints to disable bypass and save, then continue in the terminal.
- Choose the providers you want. Press Enter to skip a provider. For a selected provider, press Enter at the model prompt to accept the suggestion, or type a different model ID. Enter `-` to skip setting that variable.
- Paste a key only at its **hidden** API key prompt. Nothing appears as you type. Press Enter to skip. Existing settings stay in place unless you choose to replace them.

The script passes each key to `gh secret set` over standard input. It writes no key file and makes no model calls. Run `python3 .github/Blasto-Models.py --check` to see which names are saved. This checks configuration only. A live request is needed to verify account access and billing.

The defaults favor small, low-cost models for short calculations. The project has yet to compare their accuracy. You can change them at any time.

| Provider | Suggested model ID | Provider documentation |
| --- | --- | --- |
| Claude | `claude-haiku-5-5` | [Anthropic models](https://platform.claude.com/docs/en/about-claude/models/overview) |
| OpenAI | `gpt-6-luna` | [GPT-6 Luna](https://developers.openai.com/api/docs/models/gpt-6-luna) |
| Google Gemini | `gemini-3.5-flash-lite` | [Gemini 3.5 Flash-Lite](https://ai.google.dev/gemini-api/docs/models/gemini-3.5-flash-lite) |

## Set up Claude, OpenAI or Gemini manually

Choose only the provider you want. You need API access and a model ID available to that account. A chat subscription may have separate billing. A hosted suggestion can incur charges even if verification later rejects it.

1. Open [Blasto → Settings → Environments](https://github.com/blastoinc/blasto/settings/environments). Select **New environment**, enter `blasto-models` and choose **Configure environment**. If it already exists, open it.
2. Under **Deployment branches and tags**, choose **Selected branches and tags**. Add a **Branch** rule for `main` only. Leave tags out.
3. Under **Required reviewers**, add `blasto333`. Allow self-review if you are the only reviewer. Disable administrator bypass, then save. This gives you an approval step before a hosted call.
4. Inside that environment, scroll to **Environment variables**. Click **Add environment variable**. Copy the variable name from the table and enter the model ID from your provider’s console.
5. In **Environment secrets**, click **Add environment secret**. Copy the secret name from the same row. Paste the API key into the secret value field only. Save it.

| Provider menu | Variable name | Variable value | Secret name |
| --- | --- | --- | --- |
| `anthropic` for Claude | `ANTHROPIC_MODEL` | Claude model ID from [Anthropic](https://platform.claude.com/docs/en/about-claude/models/overview) | `ANTHROPIC_API_KEY` |
| `openai` | `OPENAI_MODEL` | Model with Responses API structured output from [OpenAI](https://developers.openai.com/api/docs/models) | `OPENAI_API_KEY` |
| `gemini` | `GEMINI_MODEL` | JSON-capable model ID from [Google](https://ai.google.dev/gemini-api/docs/models), without `models/` | `GEMINI_API_KEY` |
| `runner` for Qwen | None | Built in | None |

**For example, to use Claude** add just `ANTHROPIC_MODEL` under variables and `ANTHROPIC_API_KEY` under secrets. Use the exact model ID your account can call. An ID such as `claude-haiku-5-5` is a model name. It is safe to display. Keep the key private.

Use the environment above to limit who can access the key. Avoid storing the same key as a repository-wide secret. Never put keys into variables, workflow inputs, screenshots, source files or comments. Use a separate low-budget API project when available.

## Run with your provider

Choose `cart-demo (BROKEN)`, check **Try a fix** and choose your provider. Leave **Model ID** blank to use the saved variable. To override it for one run, enter the model ID only. Check the selected commit before approving the `blasto-models` job.

Blasto sends the selected function signature, calculation and one direct failing example with its expected and actual answers. It omits the project path, source revision, unrelated functions and extra test file. The runner makes at most one model request. It does not retry with another provider. A new run or rerun may cost money again.

## Open a draft PR for a real regression

Choose `examples (WORKS)` on `main` and check **Try a fix**. **Auto PR** is already checked. Clear it for a downloadable patch only. The first checkbox controls whether Blasto can ask a model. Auto PR alone cannot trigger a model or a write. A passing suite skips the model and creates no branch. The intentionally broken `cart-demo` always stays a demonstration, even if you check both boxes.

Suppose the ticket example starts multiplying guests and staff. The model can suggest addition. A fresh job runs that exact change against the original tests and an extra group, on native and WebAssembly builds. This second check uses no model key or API call. The job that asks the model has read-only access.

Only the final job can create a branch and draft. It accepts a single changed calculation in an eligible example. It checks that `main` still points to the tested revision, uses a new branch and never overwrites a previous branch. The original regression keeps the run red. The manual workflow reads the current checkout on `main`. It does not consume artifacts from a public PR. Public comments and fork events cannot start this workflow. The draft links back to the evidence. No automated merge, signing or live hotfix follows.

**No extra environment, token or key is needed for Auto PR.** GitHub supplies a temporary `GITHUB_TOKEN`. Keep the default workflow permissions read-only. Only the draft job asks for write access to contents and pull requests. To inspect the setting with an administrator login, run the command below. A `true` result allows workflows with the right permissions to create PRs.

```sh
gh api repos/blastoinc/blasto/actions/permissions/workflow --jq .can_approve_pull_request_reviews
```

- GitHub may block PR creation with the built-in token. Check the summary for a link to open the draft manually from the verified branch. To inspect the setting, open [Actions → General](https://github.com/blastoinc/blasto/settings/actions) and look under **Workflow permissions**. **Allow GitHub Actions to create and approve pull requests** is repository-wide. You can leave it off and use the manual link. The workflow never approves a PR.
- Require human approval for anything involving authentication, permissions, payments or other sensitive behavior. Inspect the one-line diff and select **Ready for review**. Approve any pending CI runs when prompted. If checks are missing, check the PR's Actions tab and follow GitHub's [workflow trigger rules](https://docs.github.com/actions/using-workflows/triggering-a-workflow). Require all checks and Codex review of the latest commit. Resolve every comment before merging.
- A GitHub **Review deployments** prompt for `blasto-models` permits the hosted request. It makes no production changes. Re-running the model job may incur another charge.

## Understand the result

- **All examples passed.** No model job is needed, even if you selected **Try a fix**.
- **The cart demo failed.** That is expected in test-only mode. With a model, the demo passes only after Blasto verifies a change.
- **A working example failed.** Blasto can propose a fix for a single calculation in the tickets, shop or web example. Conditions and other unsupported cases need human review. A real failure stays red even when the proposed repair passes.
- **Missing key or model.** Check the names above in `blasto-models`, the provider menu and your access to the model. Confirm the environment allows the `main` branch.
- **No verified repair.** Review the failure. The model may have returned an invalid answer or failed a test. Nothing was saved to the repository.
- **Ready to use a patch.** Inspect it on a new branch. Run the tests, open a PR and resolve every review before merging. Clear **Auto PR** before the run for a downloadable patch only.

## Benchmark model behavior

[Benchmark Blasto models](../.github/workflows/benchmark.yml) lets the owner choose the model, tasks, guide and limits. For a local comparison on the runner, use the same tasks and limits for each model. Check reading accuracy, compilation and correct output separately. A successful type check can still give the wrong answer. Compare results from the same syntax revision, keep benchmark prompts and expected outputs out of training, and get permission before selecting a paid model. See the [benchmark instructions](../benchmarks/open-model/compact/ACTIONS.md).

## Generate training examples with a larger model

To download the existing programs without a model, run [Export Blasto practice examples](../.github/workflows/practice.yml). Choose the size for the reading and writing pairs. Every download includes the complete archive and its checksums. For reading practice with longer programs, use `read-all.jsonl`. It also includes the original reading pairs.

Use [Generate Blasto training programs](../.github/workflows/training.yml) on `main`. Only `blasto333` can request a batch. Reuse the provider's `*_MODEL` variable and `*_API_KEY` secret in `blasto-models`. Use a model supporting structured JSON. An optional `model_id` selects a different model for one run. Choose 1, 4 or 8 programs and leave **Allow one paid call** off to see how many lessons are left. For a first paid trial choose one, check the box and review the protected environment. A confirmed run allows one request with up to 4,096 output tokens. Input tokens can also cost money. Only merged files count as saved. Finish the current draft before starting the next batch. Check provider terms before generating public training data.

A separate job verifies each helper against independent tests in offline containers. A final job can open a draft containing just the passing training files. Review them before merging. [Export the training set or see each step](../benchmarks/open-model/training-v2/). No models are trained automatically.

## Test how a model handles a project

Use the [project recipes](../benchmarks/open-model/project-tasks/) to test reading, building or repair with TypeScript-style Blasto. The scorer accepts only new collections using schema 2. Earlier results remain in the archive. Run **Collect Blasto project answers** first. Try `direct` to give the model the right source file. Use `all` to compare looking it up by filename, saved map or live map. The report separates mentioning the name, selecting the file and solving the task. Review the downloaded `project.json` as text. Use its SHA-256 and the collection run ID in **Score reviewed Blasto project answers** while `main` is still on that commit. Keep the same seed for every comparison. Seed 0 uses the fixed inputs. Seeds 1–999999 add eight cases to each build and repair task. Scoring runs in isolation with no model key. **Check Blasto project controls** checks the reference answers weekly without asking a model.

## Package signing is separate

Tests and repairs never sign anything. To sign the Mac, Linux and Windows packages, follow the [signing guide](CODE_SIGNING.md).

Keep all Azure settings in `blasto-windows-signing`. If your individual identity is already verified, start with [the certificate profile and GitHub connection](../packaging/windows/SIGNING.md#connect-an-existing-public-trust-profile). The test action needs no Azure access.
