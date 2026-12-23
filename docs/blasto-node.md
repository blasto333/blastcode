# Run Blasto tasks with `blasto-node`

[Blasto Core](https://github.com/blastoinc/core) is a small, provider-agnostic
manager for coding agents. It runs each task in its own git worktree, saves the result as a
patch for review, and can keep going in the background. The config in
[`blasto-node.json`](../blasto-node.json) points it at this repository's live task list,
[`tools/work_queue/tasks.json`](https://github.com/blastoinc/blasto/blob/main/tools/work_queue/tasks.json),
so new tasks added there are picked up on the next poll.

This is an optional add-on. It does not replace or change
[`tools/work_queue`](../tools/work_queue/README.md), and nothing here runs on its own.

## Settings in `blasto-node.json`

| Setting | Value |
| --- | --- |
| Provider | Codex CLI, `gpt-6.3-astra`, `ultra` reasoning, `included_only: true` (ChatGPT sign-in, no API key) |
| Parallel jobs | Up to 12 total, 4 each for the BLASTO, SPEC and AI streams |
| Base | `origin/main`. The `sync_command` runs `git fetch origin main` before each refresh in `watch` |
| Coordinator | Opens PRs for finished patches. With `auto_merge: false`, a person merges after review |
| State | `.blasto-node/` inside the checkout (ignored by the tool itself) |

## Standalone

Install `blasto-node` from Blasto Core with Python 3.11 or newer. The old command
name is `agent-foreman`. Sign in to Codex with your ChatGPT account.

```sh
pip install git+https://github.com/blastoinc/core.git
codex login status
```

Start with `plan` in a clean checkout. Only use `--execute` when you want to
start real agent sessions that count toward Codex usage.

```sh
blasto-node plan -c blasto-node.json        # preview routing, runs nothing
blasto-node run -c blasto-node.json --execute --limit 1
blasto-node status -c blasto-node.json
blasto-node watch -c blasto-node.json --execute   # keep running and pick up new tasks
blasto-node ui -c blasto-node.json          # local dashboard
```

Create a `STOP` file in `.blasto-node/` to stop `watch`. Review saved patches in
`.blasto-node/jobs/<task id>/change.patch` before relying on them.

## With the Cloudflare Control Plane

Use the [Blasto Core control plane](https://core.blasto.dev) to watch progress,
answer questions and manage machines from a browser. Choose `watch` to run the
queue or `worker` to join a machine. The worker example reads the machine's
token from the shell variable `NODE_TOKEN`.

```sh
blasto-node watch -c blasto-node.json --execute --control-plane https://core.blasto.dev
blasto-node worker --control-plane https://core.blasto.dev --token "${NODE_TOKEN:?Set NODE_TOKEN first}" --execute
```

Standalone runs keep working if the control plane is unreachable.

Without `--execute`, the worker only registers the machine and does not take tasks.

## Differences from `tools/work_queue`

Blasto Core does not apply the queue's per-job file rules. `tools/work_queue/run.py`
tells each job which new files it may add and rejects edits to existing files; Blasto Core
saves every change a job makes as `change.patch`. Until Blasto Core can enforce those
rules, check each patch against the job's allowed paths and reject edits to existing files
or tests during review.

## Before a live run

Follow the same precautions as [`tools/work_queue`](../tools/work_queue/README.md#before-a-live-run):
use a dedicated machine with no private files or paid API keys, check the
[handoffs](handoffs/README.md) and open PRs, and do not run two queues on the same tasks at once.
