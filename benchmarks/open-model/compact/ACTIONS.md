# Compare Blasto models in GitHub Actions

Try two reading questions without an API key. See how many answers matched and how long they took.

**Available after this PR lands.** Both workflows require the repository owner, `main` and a fresh **Run workflow**. They skip job reruns. Pull requests never trigger model calls.

The source workflow uses the [TypeScript-style fixtures](../evaluation/) and checks their hashes before making requests. Keep older reported results separate. To compare with real TypeScript, use the [static comparison](../typescript/).

## Try a small run

1. Open **Actions → [Benchmark Blasto models](https://github.com/blasto333/blasto/actions/workflows/benchmark.yml) → Run workflow**. Choose `main`.
2. Pick `qwen15`, suite `compact`, skill `read`, guide `public`, limit `2`, repeats `1` and budget `standard`. Leave `model_id` blank and `confirm_cost` unchecked.
3. Select **Run workflow**. Reading scores appear in **Summary**. Choose `write` or `both` on a new run to collect programs for review.

## Choose a model and workload

| Model choice | What runs |
| --- | --- |
| `qwen05`, `qwen15` | Qwen2.5-Coder 0.5B or 1.5B |
| `smol036`, `smol17` | SmolLM2 360M or 1.7B |
| `llama1`, `llama3` | Llama 3.2 1B or 3B |
| `local-three` | `qwen15`, `smol17`, `llama3` |
| `local-six` | All six CPU models above |
| `openai`, `anthropic`, `gemini` | One hosted GPT, Claude or Gemini model |
| `frontier` | All three hosted providers |

Local models run on the GitHub runner's CPU with a 4,096-token context, temperature 0 and seed 42.

- **Suite and limit.** `compact` has 8 tasks per skill. `focus`, `fresh-v2`, `cards` and `mixed` each have 32. Sample 1, 2, 4, 8, 16 or all.
- **Guide.** `public` uses the saved [llms.txt](../evaluation/llms.txt). `compact` uses shorter guides and labels reading inputs. `paired` compares both. `all` adds a third version with reading examples or the opening line of `main` for writing.
- **Budget.** `standard` allows 64 output tokens for reading and 384 for writing. `long` allows 512 and 768.
- **Calls.** Multiply tasks per skill × skills × guides × repeats (1–3) × models. Limit `2` with `both`, `paired`, one repeat and `frontier` makes 24 calls. Maximum **192 per local model** or **48 hosted calls total**. No automatic retries.

## Set up paid models only if needed

In **Settings → Environments**, create `blasto-models` and restrict it to `main`. Add each selected provider's key as an environment secret and public model ID as an environment variable. Keep keys only here. GitHub can fall back to a repository or organization secret of the same name.

| Provider | Secret | Variable |
| --- | --- | --- |
| OpenAI Responses | `OPENAI_API_KEY` | `OPENAI_MODEL` |
| Anthropic Messages | `ANTHROPIC_API_KEY` | `ANTHROPIC_MODEL` |
| Google Gemini | `GEMINI_API_KEY` | `GEMINI_MODEL` |

Choose a supported text model. There is no built-in hosted ID. Only a single hosted provider accepts a `model_id` override. Groups and local models reject it. Provider defaults control sampling and reasoning, which can consume output tokens.

Check access and prices before selecting `confirm_cost`. The workflow checks key presence and model ID format only. Failed calls can cost money. There is no dollar cap. Only public tasks and guides go to providers. Keep keys and personal data out of inputs and artifacts. Never paste raw replies or secrets into logs.

## Review and score writing

1. Wait for the benchmark to finish. Copy the number after `/actions/runs/` in its URL. Download and unzip one artifact, such as `benchmark-qwen15`. Its **Collect qwen15** job must have succeeded. Other models may have failed. Cancelled runs are ineligible. Both workflows keep artifacts for **14 days**.
2. Read every writing reply in `answers.json` without running it. Stop if anything looks unsafe. Verify the unchanged file's SHA-256 fingerprint against the benchmark summary with `sha256sum answers.json` on Linux or `shasum -a 256 answers.json` on macOS.
3. Open **[Score reviewed Blasto programs](https://github.com/blasto333/blasto/actions/workflows/score-benchmark.yml) → Run workflow**. Enter the number in `run_id` and choose the individual model, such as `qwen15`. Paste only the 64 lowercase hexadecimal characters into `reviewed`. Leave `edits` blank. Scoring checks reference programs first, then runs reviewed answers in offline containers. It calls no model.
4. If `scores-qwen15` contains `suggestions.json`, inspect every edited copy. Verify that file's fingerprint against the scoring summary. To test those copies, start another scoring run with the original inputs plus this second fingerprint in `edits`.

Both scoring steps require the original `main` commit. If it has changed, start a new benchmark.

## Read the scores

**Reading** requires exact output with one optional final newline. **Behavior** requires five exact outputs on both native and WebAssembly builds. **Checks** also requires the requested parameter names and types in order and passing inline tests. Read the source to verify requirements such as using a loop. **After** includes unchanged answers. Gains and losses compare matching tasks and repeats against `public`.

The summary and `summary.json` show input and output tokens, unfinished replies including blocks, median time and p95, the time within which 95% of requests finished. Output tokens per second uses total request time, including prompt processing and network delays. It excludes server startup and scoring. Providers can count tokens differently.
