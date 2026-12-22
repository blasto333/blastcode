# Run Blasto with agent-foreman

[agent-foreman](https://github.com/blasto333/agent-foreman) is a small, provider-agnostic
manager for coding agents. It runs each task in its own git worktree, saves the result as a
patch for review, and can keep going in the background. The config in
[`agent-foreman.json`](../agent-foreman.json) points it at this repository's live task list,
[`tools/work_queue/tasks.json`](https://github.com/blasto333/blasto/blob/main/tools/work_queue/tasks.json),
so new tasks added there are picked up on the next poll.

This is an optional add-on. It does not replace or change
[`tools/work_queue`](../tools/work_queue/README.md), and nothing here runs on its own.

## Settings in `agent-foreman.json`

| Setting | Value |
| --- | --- |
| Provider | Codex CLI, `gpt-6.3-astra`, `ultra` reasoning, `included_only: true` (ChatGPT sign-in, no API key) |
| Parallel jobs | Up to 12 total, 4 each for the BLASTO, SPEC and AI streams |
| Base | `origin/main`; `sync_command` runs `git fetch origin main` before each refresh in `watch` |
| Coordinator | Opens PRs for finished patches; `auto_merge: false`, so a person merges after review |
| State | `.agent-foreman/` inside the checkout (ignored by the tool itself) |

## Standalone

Install agent-foreman (Python 3.11 or newer) and sign in to Codex with your ChatGPT account:

```sh
pip install git+https://github.com/blasto333/agent-foreman.git
codex login status
```

From a clean checkout of this repository:

```sh
agent-foreman plan -c agent-foreman.json        # preview routing, runs nothing
agent-foreman run -c agent-foreman.json --execute --limit 1
agent-foreman status -c agent-foreman.json
agent-foreman watch -c agent-foreman.json --execute   # keep running and pick up new tasks
agent-foreman ui -c agent-foreman.json          # local dashboard
```

Commands preview by default. Only `--execute` starts real agent sessions, which use Codex
usage. Create a `STOP` file in `.agent-foreman/` to stop `watch`. Review saved patches in
`.agent-foreman/jobs/<task id>/change.patch` before relying on them.

## With the Cloudflare Control Plane

To watch progress, answer questions and manage machines from a browser, deploy the
[agent-foreman control plane](https://github.com/blasto333/agent-foreman#60-second-setup) to
Cloudflare, then either pass its URL or join a machine as a worker:

```sh
agent-foreman watch -c agent-foreman.json --execute --control-plane https://<your-foreman>.workers.dev
agent-foreman worker --control-plane https://<your-foreman>.workers.dev --token <node-token> --execute
```

Standalone runs keep working if the control plane is unreachable.

Without `--execute`, the worker only registers the machine and does not take tasks.

## Differences from `tools/work_queue`

agent-foreman does not apply the queue's per-job file rules. `tools/work_queue/run.py`
tells each job which new files it may add and rejects edits to existing files; agent-foreman
saves every change a job makes as `change.patch`. Until agent-foreman can enforce those
rules, check each patch against the job's allowed paths and reject edits to existing files
or tests during review.

## Before a live run

Follow the same precautions as [`tools/work_queue`](../tools/work_queue/README.md#before-a-live-run):
use a dedicated machine with no private files or paid API keys, check the
[handoffs](handoffs/README.md) and open PRs, and do not run two queues on the same tasks at once.
