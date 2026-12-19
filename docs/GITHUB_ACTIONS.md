# Run Blasto tests on GitHub

**Start without an API key.** In [Test Blasto examples](https://github.com/blasto333/blasto/actions/workflows/repair.yml), select **Run workflow**. Pick the branch `main` and keep the defaults. Select **Run workflow** again.

Blasto checks five working examples on Linux and in WebAssembly. The summary shows how many tests passed. **Try a fix** starts unchecked. A test-only run never downloads a model or requests provider credentials.

Only the `blasto333` account can run these jobs. GitHub may show the button to other users with write access. The workflow checks both the original actor and the user who requested a rerun. It skips other users, branches, tags and repositories. Normal PR checks still run independently.

## See a fix without a paid API

1. Select **Run workflow** on `main`.
2. Choose `cart-demo` and check **Try a fix**.
3. Keep the provider set to `runner`. Leave **Model ID** blank.
4. Run the workflow and open its summary.

Three $5 items should cost $15. The demo adds the numbers and gets $8. Blasto asks Qwen for one suggestion on the GitHub runner. A useful answer multiplies the numbers. Blasto tests a temporary copy on both targets and checks another cart that the model never saw.

When the fix passes, open **Artifacts → verified-repair**. Read `suggestion.patch` to see the change and `report.json` to see the checks. The artifact is available to signed-in readers of this public repository for up to seven days. Keep examples public and never put credentials in the code or tests.

This uses [standard GitHub-hosted Linux runners for public repositories](https://docs.github.com/billing/concepts/product-billing/github-actions). The workflow downloads pinned copies of llama.cpp and Qwen2.5-Coder 1.5B from their public publishers and checks their hashes. No paid inference API, GitHub Models subscription or local model installation is needed. The [GitHub Models API](https://docs.github.com/en/github-models) has retired.

## Set up Claude, OpenAI or Gemini

Choose only the provider you want. You need API access and a model ID available to that account. A chat subscription may have separate billing. A hosted suggestion can incur charges even if verification later rejects it.

1. Open [Blasto → Settings → Environments](https://github.com/blasto333/blasto/settings/environments). Select **New environment**, enter `blasto-models` and choose **Configure environment**. If it already exists, open it.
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

**For example, to use Claude** add just `ANTHROPIC_MODEL` under variables and `ANTHROPIC_API_KEY` under secrets. Use the exact model ID your account can call. An ID such as `claude-sonnet-4-6` is a model name. It is safe to display. Keep the key private.

Use the environment above to limit who can access the key. Avoid storing the same key as a repository-wide secret. Never put keys into variables, workflow inputs, screenshots, source files or comments. Use a separate low-budget API project when available.

## Run with your provider

Choose `cart-demo`, check **Try a fix** and choose your provider. Leave **Model ID** blank to use the saved variable. To override it for one run, enter the model ID only. Check the selected commit before approving the `blasto-models` job.

Blasto sends the selected function signature, calculation and one direct failing example with its expected and actual answers. It omits the project path, source revision, unrelated functions and extra test file. The runner makes at most one model request. It does not retry with another provider. A new run or rerun may cost money again.

## Understand the result

- **All examples passed.** No model job is needed, even if you selected **Try a fix**.
- **The cart demo failed.** That is expected in test-only mode. With a model, the demo passes only after Blasto verifies a change.
- **A working example failed.** Blasto can propose a fix for a single calculation in the tickets, shop or web example. Conditions and other unsupported cases need human review. A real failure stays red even when the proposed repair passes.
- **Missing key or model.** Check the names above in `blasto-models`, the provider menu and your access to the model. Confirm the environment allows the `main` branch.
- **No verified repair.** Review the failure. The model may have returned an invalid answer or failed a test. Nothing was saved to the repository.
- **Ready to use a patch.** Inspect it on a new branch. Run the tests, open a PR and resolve every review before merging. The action cannot push a change, approve a PR, sign software or publish a release.

## Windows signing is separate

Keep all Azure settings in `blasto-windows-signing`. If your individual identity is already verified, start with [the certificate profile and GitHub connection](../packaging/windows/SIGNING.md#connect-an-existing-public-trust-profile). The test action needs no Azure access.
