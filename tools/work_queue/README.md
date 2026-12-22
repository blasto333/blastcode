# Run a few Blasto jobs at a time

Use one queue to split [50 or 100 candidate tasks](tasks.json) across Blasto, Spec and AI. Blasto Vibe tasks belong to AI. Choose the mix and change it while the queue runs. The coordinator is separate and reviews the results.

This is an optional **local** tool. Each job uses one short-lived Codex CLI session and a fresh copy of the same source. Nothing opens a Cloud chat, writes to GitHub, changes a schedule or publishes software. This chat cannot see a private queue on another machine. Only the owner or a coordinator with access to that machine can inspect its results.

## Preview for free

From the repository root, use Python 3.11 or newer on Linux or macOS. These commands stay offline.

```sh
python3 tools/work_queue/run.py plan --count 100
python3 tools/work_queue/run.py plan --count 50 --ai 0
python3 -B tools/work_queue/test_run.py
```

The first 50 jobs include 20 language tasks, 15 Spec tasks and 15 AI tasks. Choosing 100 doubles each count. A task is a question to investigate. Check whether it already works before making a change.

## Before a live run

- Use a dedicated, disposable machine or account with no private files, unrelated projects, paid API keys or production access. The CLI limits writes and disables direct worker network access. **Separate folders do not isolate reads.** Only use trusted public source. The runner excludes Git metadata, benchmarks, local edits and hidden files from worker copies.
- Use a reviewed checkout at the current protected `blasto333/blasto` main commit. Install Git, the GitHub CLI with read access and a Codex CLI supporting the options in [run.py](run.py). Check `gh auth status` and `codex login status`. Use ChatGPT sign-in. Real runs consume Codex usage and can hit limits. Check your allowance first. No API key is needed.
- Check the [handoffs](../../docs/handoffs/README.md), PRs, human assignments and other running sessions first. Use one queue folder on one machine. A second folder or machine has its own lock and could duplicate jobs. Keep the default folder outside the checkout. You may specify a private folder with `--state` on every command.
- Workers have a temporary home and offline Cargo. They cannot rely on your usual rustup or Cargo cache. To enable Rust checks, install the WASI target in advance, put the directory containing the real `rustc` and `cargo` first on PATH (for rustup, `export PATH="$(dirname "$(rustup which rustc)"):$PATH"`), and prepare a read-only, credential-free vendor directory outside the queue with `cargo vendor --locked --offline /absolute/path/to/vendor` from a prefilled cache. Install the source replacement settings it prints in a clean `config.toml` next to that directory, using the absolute path. Supply that file to offline test commands with `cargo --config /absolute/path/to/config.toml test --locked --offline` on the disposable machine. Otherwise rerun missing checks during review.

## Start with three jobs

After reviewing the plan and your usage limits, start one job in each stream.

```sh
python3 tools/work_queue/run.py run --count 100 --limit 3 --jobs 3 --blasto 1 --spec 1 --ai 1 --execute
```

| Option | Effect |
| --- | --- |
| `--count` | Select the first 50 or all 100 tasks. Keep this choice for the whole queue. |
| `--limit` | Start at most this many new jobs in one invocation. Defaults to 3. |
| `--jobs` | Maximum running at once across streams. Initially 1. |
| `--blasto`, `--spec`, `--ai` | Maximum running at once in that stream. Initially 6 each, subject to the total. |
| `--timeout` | Seconds per job. Defaults to 1,800 and accepts up to 7,200. |
| `--execute` | Required with `run` to start real sessions. Without it, preview only. |

Choose **0 to 12** for the total (`--jobs`) and for each stream. A new queue starts with **1 job total** and a cap of **6 per stream**. To run up to 12 jobs at once, raise the total and make sure the active streams have enough slots. The batch limit still applies. Your account and machine may support fewer jobs. Check usage and free disk space before increasing the limits.

Preview a split of four jobs per stream without starting any jobs or changing saved limits.

```sh
python3 tools/work_queue/run.py plan --count 100 --jobs 12 --blasto 4 --spec 4 --ai 4
```

## Change the mix

In another terminal in the same repository, let two language jobs and one Spec job run. Pause AI.

```sh
python3 tools/work_queue/run.py set --jobs 3 --blasto 2 --spec 1 --ai 0
python3 tools/work_queue/run.py status
```

To focus exclusively on AI, use `set --jobs 2 --blasto 0 --spec 0 --ai 2`. To pause all new jobs, use `set --jobs 0`. Reducing a limit lets current jobs finish. Increasing it can fill free slots during a run. Limits are saved locally. Unspecified values stay unchanged. A preview lists catalog entries based on the flags you pass, without consulting saved limits or GitHub.

The command exits when it hits the batch limit or there is no eligible work left. A limits change alone never starts the runner. To continue with up to ten more jobs, run the following.

```sh
python3 tools/work_queue/run.py run --count 100 --limit 10 --jobs 3 --blasto 1 --spec 1 --ai 1 --execute
```

After copying the source for each job, the runner rechecks the protected main commit and open PRs before reserving that job. A changed base stops new work. A pause or an open PR for one stream leaves its jobs waiting while other eligible streams can start. An open coordinator PR holds all new jobs. GitHub can still change between the check and launch. For a quick stop, create a `STOP` file in the queue folder. Remove that file only when ready to resume.

## Review results

The default folder is `~/.blasto-work`. Each completed task has a prompt, a private report and a result. The runner rejects edits to every existing file, including embedded tests. It accepts only new standalone examples or helpers with the exact paths named in that job's prompt. For example, BLASTO-001 can add `examples/job_001.blasto` or `src/job_001.rs`. If an existing file needs a change, the worker describes it in the report for a maintainer to implement. Jobs that propose edits also have a `change.patch`. Inspect a patch before considering it. No patch is applied automatically.

```sh
python3 tools/work_queue/run.py status
git apply --stat "$HOME/.blasto-work/BLASTO-001/change.patch"
git apply --check "$HOME/.blasto-work/BLASTO-001/change.patch"
```

- If setup stopped after saving `queue.json` but before writing `limits.json`, first verify that no runner is active. Restore all four limits with `python3 tools/work_queue/run.py set --jobs 0 --blasto 1 --spec 1 --ai 1`. Check `status` before resuming.
- **waiting** means no job folder exists. **unfinished** means the job is running or was interrupted. **blocked** means the command or a scope check failed. Check the job folder before taking action.
- **review** means a report arrived. Read it, inspect any patch and check overlap warnings. A job may find no change is needed. Treat output as untrusted. Never post private reports or accept a proposed change without reviewing and testing it.
- The runner stops filling slots after an error. It never retries an unfinished or blocked job automatically. Verify the process has stopped and inspect its work. To retry intentionally, move just that job folder to a private archive outside the queue. Resume on the same base. If main changed, review the remaining work before starting a new queue. A new folder starts from scratch.
- Group compatible changes in a clean worktree for each stream. Check the latest handoff and open work again, update the handoff and [review notes](../../REVIEW.md), and follow the [PR rules](../../AGENTS.md). Keep one PR per stream. This tool has no approval or merge authority.
