# Test an AI coding assistant with Blasto

Does your assistant know what a program prints? Can it build a new one? If you give it a bug, can it fix the right line and leave everything else working?

Use these recipes for TypeScript-style Blasto. The [archived results](lines/evidence/) used earlier syntax. Pick a row below. Open **Actions** in GitHub, choose the named workflow and select **Run workflow** on `main` as the repository owner. Start with a CPU model. No API key is needed. A workflow appears on the default branch once its change lands.

## Start small

| I want to… | Workflow | What to choose |
| --- | --- | --- |
| Check that the answers are still right | [Check Blasto reading and file choices](../../.github/workflows/lines.yml) | `controls` checks 24 predictions and 60 inputs for new programs on native Linux and WebAssembly. Seed `42` adds 60 more inputs. This runs Mondays at 06:37 UTC with a rotating seed. |
| Try one model | [Benchmark Blasto models](compact/ACTIONS.md) | `qwen15`, suite `compact`, skill `read`, guide `public`, limit `2`, one repeat, standard budget. |
| Compare six models on several printed lines | [Check Blasto reading and file choices](lines/) | Pick `local-six` for three families at two sizes each. Compare the public guide, short instructions and one worked example. Also check whether a model can pick one file out of four. |
| Ask for new programs | [Benchmark Blasto models](compact/ACTIONS.md) | `local-six`, suite `lines`, skill `write`, guide `paired`, limit `all`, one repeat. Inspect each answer as text. Then run **Score reviewed Blasto programs** for that model. |
| Try a compiler suggestion | [Score reviewed Blasto programs](compact/ACTIONS.md#review-and-score-writing) | For `lines`, use seed `42` for five different checks per program. Review any suggested copies before scoring again with the same seed. Check how many now compile and how many pass every test. |
| Check whether training helps | [Train and compare the Blasto reading adapter](compact/ACTIONS.md#compare-writing-before-and-after-training) | Use the same 24 reading and 12 writing tasks twice with each guide. Review and score both sets of programs. Compare the paired scores. |
| Practice a repair without a provider | [Test Blasto examples](../../docs/GITHUB_ACTIONS.md#see-a-fix-without-a-paid-api) | Try the intentionally broken cart. The demo stays broken so you can run it again. |

**Check the code as well as the result.** Try `qwen15` with `lines`, `write`, `all` guides, limit `all` and one repeat. In [our earlier run](lines/evidence/#does-giving-a-larger-model-the-first-line-help), every guide answered the audition question correctly but skipped the requested helper function.

The baseline uses a [saved copy of llms.txt](evaluation/llms.txt) and the question. Keep the same questions, version, model, guide, limits and machine when comparing one change. A repeat tells you about timing variation. It adds no new questions.

## Work on a project

The [project suite in PR #124](https://github.com/blastoinc/blasto/pull/124) adds these recipes when merged. It starts with a playbill, a podcast and a station, spanning 1, 4 and 12 files. Larger production applications still need their own trials.

1. Run **Check Blasto project controls**. Choose a seed to try another set of inputs. The weekly check rotates seeds. Save the same seed for every model.
2. In **Collect Blasto project answers**, choose `all` sizes, one repeat and `local-six`. Start with `read` and `direct` to give each model the right file. Then compare `files`, `saved` and `cli` with the same questions. The runner reads the map on behalf of the model. The saved version works without a terminal.
3. Switch to `repair` to fix one rule while keeping other behavior. Try `build` separately for a new program. A repair attempt must leave the tests and unrelated code alone.
4. Read each downloaded answer as plain text. In **Score reviewed Blasto project answers**, use its fingerprint, the original run number, the model and the same seed. Count a missed file as a failure on the full task. Compare with the result when given the right file.

## Make more practice and test sets

**For practice**, [generate training examples](training-v2/) and verify the expected output on both targets before accepting the draft PR. [PR #123](https://github.com/blastoinc/blasto/pull/123) adds batches and **Export Blasto practice examples** by program size. Leave paid calls off for a preview. Adding practice programs does not change the frozen [adapter training set](lines/FIT.md).

**For testing**, use a separate author and a different problem. Write the question and expected results first. Include a normal input, an empty or small one, the exact cutoff and a value on each side. Check that the original bug actually fails. Keep the answers, fixes and related variants out of the prompts and training data. [Build a new suite](lines/#add-a-new-suite) in a PR and keep the old results. Rerun both the old and new settings on the new questions.

## Keep a result you can trust

- Save the commit, run ID, settings, weights, prompts, raw replies, review fingerprints, scores and test seed before artifacts expire. Keep credentials and private projects out of the archive. The [reading study](lines/evidence/) shows a public example.
- Count exact predictions, valid code, input names and types, correct behavior, required helpers or loops and successful fixes separately. Check implementation requirements by reading the source. Compare the same question before and after. Report losses even when the total improves.
- Record input and output tokens and time per request. Check lookup, model, compilation and program time separately. Use [runtime tests](../) to measure the compiled program. A slow model response says little about program speed.
- Recheck three model families at two sizes and a second unseen set before changing defaults. Larger hosted models are an optional comparison and can incur charges. Public PRs and scheduled checks never start a model in these recipes.
