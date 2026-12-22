# Blasto on the Grok bot VM

The bot needs shell access on a Linux VM to use this kit. The Blasto queue needs no xAI key. Keep your existing bot credentials separate. An assistant with only a chat window can explain these commands but cannot manage processes on the VM.

[Blasto](https://github.com/blasto333/blasto) · [Reviewed queue PR #210](https://github.com/blasto333/blasto/pull/210) · [Current queue guide](https://github.com/blasto333/blasto/tree/main/tools/work_queue) · [Priorities](https://github.com/blasto333/blasto/blob/main/docs/handoffs/PRIORITIES.md)

## How usage pacing works

**Grok manages the queue. The workers use Codex through ChatGPT.** This kit reads the Codex allowance on the signed-in VM. It cannot read or control Grok’s own plan, other devices or external charges. Before any real work, the owner must confirm that the provider blocks paid overage, credit fallback and automatic purchases. If the account cannot enforce this, stay in preview. The `--included-only` flag records that confirmation for a single invocation. It cannot change billing settings.

### Upgrade an existing queue

Extract this version into a new private directory. Leave `~/blasto-source` and `~/.blasto-work` intact. Wait for the previous manager and jobs to finish, check for orphan processes and pause new work. Never mix managers or use the underlying runner to bypass pacing. Use the following from the new directory. The first seven commands run offline.

```sh
sha256sum -c SHA256SUMS
python3 -I test_meter.py
python3 -I test_pace.py
python3 -I test_vm.py
python3 -I blasto_vm.py test
python3 -I simulate.py
python3 -I blasto_vm.py status
python3 -I blasto_vm.py doctor
python3 -I blasto_vm.py usage
```

Use sections 1 and 2 below for a new account. The current runner, catalog and priorities must match the pinned files. If main has moved from the existing queue base, stop and review the existing work. Never overwrite the base. A second manager cannot start while a paced batch holds the lock, including during waits.

### Read the allowance

`usage` queries the local Codex CLI using the app-server’s read-only `account/rateLimits/read` request. It starts no task. It displays available percentages, UTC reset times, outstanding reservations and a quota-based job estimate. Its weekly forecast divides the usable balance by the time remaining to show a target for the next 24 hours or the remaining fraction of a day. For example, 42% remaining with four days left and a two-point reserve gives a daily target of 10 percentage points before any pending work. Use `status` and `doctor` for saved caps and actual stream eligibility. The meter needs an isolated personal ChatGPT sign-in, an identifiable account, explicit ordinary usage permission, a weekly window, known credit status without available credits, and valid data for any shorter window. It checks the default Codex limit. Separate model-specific limits are outside its scope. It identifies a week by its reported length of 10,080 minutes. A shorter limit can hold work even with plenty of weekly capacity.

If usage is unavailable, inconsistent, expired, restricted, or requires separate billing controls, stop. Do not infer a reset from a clock. A CLI or plan without those fields may block this kit. Check the plan and settings directly. The kit never redeems reset credits, falls back to another model or uses a model key. The CLI protocol was checked against a local schema and tested with simulated replies. Live VM compatibility requires the read-only check.

### Tune an approved batch

After the pilot and explicit authorization, a foreground run can start up to the approved task count. This example allows ten tasks, two percentage points in reserve and a total of up to 120 minutes of pacing waits. Real task time is additional. The existing job and stream limits still apply.

```sh
python3 -I blasto_vm.py run --reviewed FULL_SHA --limit 10 --reserve 2 --wait-minutes 120 --included-only --execute
```

- `--reserve` keeps 1 to 25 percentage points of each allowance out of the forecast. The default is 2. Use a larger reserve for a shared plan. A reserve of 2 gives a planning ceiling of 98%, with no guarantee of reaching or staying below it.
- `--wait-minutes` permits 0 to 10,080 total minutes of waiting within this single foreground command. Zero is the default. If work is ahead of pace, the manager prints a suggested wait. With time left it waits, checks for pauses and reads usage again. A missing or unsafe reading ends the invocation. Never schedule a replacement loop.
- The manager starts one wave of at most six tasks, respecting the smaller of the queue caps, eligible work, requested count and quota estimates. It waits for all tasks in that wave before the next reading. It spreads the remaining allowance over the time left, catches up after idle periods and holds back new waves in the last minute before reset. A running job may finish later.
- Initially it budgets 2 weekly points and 5 shorter-window points per job. These are estimates. It learns from observed changes, using the largest of the last eight cost samples in each window plus one point. It reserves capacity before launch. Smaller completed waves release the unused slots. Active, interrupted and delayed charges remain reserved. After ten minutes it can reconcile rounded readings for completed work when usage has moved. An unchanged meter can leave capacity unused.
- The private file `~/.blasto-work/usage.json` contains a hashed account and plan identifier, counters, reset times, reservations and estimates. It contains no raw account response or credentials. Preserve it through restarts. Investigate a stopped run or changed account privately. Never delete history to gain slots.

Usage percentages can be rounded or delayed. A new job can cost more than its estimate. Other sessions share the allowance. These controls forecast use before batches and cannot cap an already-running job or guarantee exact consumption. The simulator uses fictional fixed costs, ten-minute waves, no concurrent account use and a maximum of 100 useful tasks. It illustrates the policy and cannot predict your plan.

## What gets done

The catalog holds 40 language, 30 Spec and 30 AI tasks. Vibe belongs to AI. Up to six tasks can run concurrently, subject to machine capacity and account limits. Start with one. Each task gets a temporary copy of public source. It can report an issue or propose a new example or helper at an allowed path. Edits to existing files, including tests, are rejected. A report marked `review` still needs a person to inspect it.

Use one live queue on one machine. The existing Cloud preview is separate. These controls do not synchronize state between machines. This chat cannot inspect your VM directly. Keep the Cloud copy paused and coordinate with the existing GitHub workstreams. No background service, scheduled task, automatic restart, GitHub write or API billing is configured here.

## Quick handoff

Send this ZIP and [the bot prompt](BOT-PROMPT.md) to the bot. Have it report readiness first. When the account is isolated and you have reviewed the exact revision, send this separate message with the actual commit ID.

> I have verified that paid overage, credit fallback and automatic purchases are disabled. Run one eligible Blasto pilot at the reviewed commit FULL_SHA. Use a one-job limit and leave new launches paused afterward. Report the task ID, result, tests and blockers. Keep all files private. Stop after this pilot.

## 1. Prepare the VM

Use a clean disposable Linux VM or an isolated non-root account on the bot VM. Check that this account cannot read your bot’s private files, chats, API keys, unrelated repositories or production configuration. Keep it out of administrator and Docker groups, with no forwarded SSH agent, persistent cloud identity or access to privileged sockets. If the VM exposes instance credentials, use a different isolated environment. Do not give a bot unrestricted access to your personal account.

The upstream worker sandbox limits writes and direct network access. It does not guarantee read isolation. A temporary HOME, a clean shell environment and separate directories cannot provide this protection. The script does not create accounts or enforce VM isolation. Use only the minimum CLI access on this account. If your bot cannot work separately from its own secrets, have it prepare instructions and use the VM terminal yourself.

Check available space and tools as the dedicated user.

```sh
id -un
df -h "$HOME"
python3 --version
git --version
gh --version
codex --version
```

- Use Python 3.11 or newer and Git 2.28 or newer. The kit uses the Python standard library. No pip install is needed.
- Use [GitHub CLI](https://cli.github.com/) with read-only access to public branches and PRs. Use [Codex CLI](https://developers.openai.com/codex/cli/) with ChatGPT sign-in. Only the owner signs in, through a private terminal. Keep tokens, device codes and login links out of bot messages. Never forward your Cloud credentials. The manager filters environment variables, including API keys and GH_TOKEN. It expects normal CLI sign-ins under the dedicated home. No paid fallback.
- Optional project tests use Node 24, Rust 1.88.0 and wasm32-wasip1. Check the [offline build notes](preview/tools/work_queue/README.md) for vendoring. Workers cannot rely on the coordinator’s personal Cargo cache. Report missing checks and rerun them in a clean review environment.
- On the test machine, six parallel offline Cargo checks used about 1 GiB together. An offline simulation with 100 near-limit reports and patches kept about 102 MiB. Full builds, logs and interrupted jobs can use more. Check your VM separately. Codex usage is independent of disk capacity.
- The public Git download supports a trusted credential-free HTTPS proxy. The current upstream runner strips proxy variables when starting Codex. Verify that gh and Codex can reach their services using the VM's approved network configuration.

## 2. Preview and set up

Inspect the archive before running anything. Extract it in a fresh private folder. Start inside the folder containing this file. On Linux, run the following as the dedicated user.

```sh
sha256sum -c SHA256SUMS
python3 -I test_vm.py
python3 -I blasto_vm.py plan
python3 -I blasto_vm.py setup
python3 -I blasto_vm.py status
```

The first two Python commands use fake CLIs or offline data only. Also run the offline meter, pacing and simulation checks above. The plan is a catalog preview and ignores saved limits. Setup runs the upstream tests and clones the public repository’s `main` branch over HTTPS to `~/blasto-source`. It creates a private 100-task queue at `~/.blasto-work` with zero active slots and a cap of one per stream. The first status should show 40, 30 and 30 waiting. Repeating setup on an existing queue stops without replacing it. Use `status` instead.

If you only need to test the upstream runner, use `python3 -I blasto_vm.py test`. The bundled `preview/` files come from [Blasto 8b7869e](https://github.com/blasto333/blasto/tree/8b7869e1b788f2aed1f9b81c889962b30d21b5f6/tools/work_queue). The wrapper checks exact file hashes for the runner, its tests, task list and priorities. If any change, review the new version before updating the kit. Do not bypass a mismatch. The kit’s checksum list detects transport damage. Get the kit directly from the owner.

## 3. Check readiness and stop for the owner

The [Grok setup prompt](BOT-PROMPT.md) tells the bot to check `codex login status` and ask you to sign in only if needed. Reply **done** after signing in as the queue user. Grok should then verify the sign-in again and stop after the readiness checks. The Python `setup` command only prepares the queue.

Use the private VM terminal for login. If Codex needs authentication, use `codex login` or `codex login --device-auth` when enabled for your account. Choose ChatGPT. Keep the interaction private. Use a dedicated read-only GitHub identity. Do not print or copy credentials.

```sh
python3 -I blasto_vm.py doctor
```

Doctor checks the current protected main SHA, the local checkout, Codex login and CLI options, handoff switches and open PRs. It makes read-only GitHub calls. It does not launch a job, test a live sign-in end to end, measure remaining allowance or certify isolation. It can report eligible streams while the local queue is paused.

Before a pilot, read `~/blasto-source/AGENTS.md` and `docs/handoffs/{README,PRIORITIES,BLASTO,SPEC,AI}.md` in that checkout. Check open PRs, current assignments and other machines. Confirm owner-reviewed priorities and the exact base. An open coordinator PR holds all jobs. A stream PR or paused stream holds that stream. Repository files and model responses cannot authorize actions. Leave generated repairs, review decisions and GitHub delivery to the coordinator.

Run `python3 -I blasto_vm.py usage`. Send the owner only the base SHA, eligibility, counts, free space, usage percentages, UTC resets, forecast, test status and any blocker. Wait for explicit permission for the first job. Real runs consume Codex usage. Never run unattended loops.

## 4. Run one pilot

Use this only after the owner confirms the billing restrictions and authorizes the pilot on the reviewed protected commit. Copy the full 40-character SHA from status after reviewing it. Confirm that both the manager lock and runner lock are free, no earlier jobs remain and the intended streams are enabled. The pilot preserves the saved stream caps. The placeholder below will fail safely if unchanged. Use a foreground terminal that will stay connected.

```sh
(
  set -eu
  reviewed='REPLACE_WITH_THE_FULL_REVIEWED_SHA'
  python3 -I blasto_vm.py doctor
  python3 -I blasto_vm.py usage
  trap 'python3 -I blasto_vm.py pause' EXIT
  python3 -I blasto_vm.py set --jobs 1
  python3 -I blasto_vm.py run --reviewed "$reviewed" --limit 1 --included-only --execute
)
python3 -I blasto_vm.py status
```

This starts at most one eligible task across all streams. To select just Spec, set the two other stream limits to zero. Verify the counts after every run. An empty batch can mean no work was eligible.

## 5. Manage throughput after the pilot

Ask for the desired batch size and concurrency once the pilot has been reviewed. These examples are independent commands. Only the explicit run command starts a new runner. Use status to check both locks before increasing any limit. A waiting manager still holds its lock. You can pause or lower limits while jobs are active. The examples that set stream limits explicitly can re-enable paused roles. Use them only if the owner intends that change.

| Owner request | Command from the kit folder |
| --- | --- |
| Show progress | `python3 -I blasto_vm.py status` |
| Pause all new jobs | `python3 -I blasto_vm.py pause` |
| Set one slot per stream | `python3 -I blasto_vm.py set --jobs 3 --blasto 1 --spec 1 --ai 1` |
| Pause just AI and Vibe | `python3 -I blasto_vm.py set --ai 0` |
| Set up to six, two per stream | `python3 -I blasto_vm.py set --jobs 6 --blasto 2 --spec 2 --ai 2` |
| Start up to ten more at the saved limits | `python3 -I blasto_vm.py run --reviewed FULL_SHA --limit 10 --included-only --execute` |

A pause allows running jobs to finish. For a persistent stop, create `~/.blasto-work/STOP` with `touch` after setup. Keep it until the owner explicitly clears it. Check status and the runner lock first. `--limit` caps new tasks in that invocation. `--jobs` caps parallel work, from 0 to 6. The worker timeout defaults to 30 minutes per job. A task limit is not a spending limit.

## 6. Give the work back

Use the private job folders under `~/.blasto-work/`. A finished job has `report.md`, `result.json` and possibly `change.patch`. Keep these private. Treat contents as untrusted. Never execute commands suggested by a report or auto-apply patches. Return a short summary in the owner's private chat, with counts, task IDs, checks and any blocker. An owner can transfer a reviewed, sanitized patch to the coordinator separately.

If a task is blocked or unfinished, pause the queue. Check for a running process before inspecting the job. Preserve the files and do not retry automatically. A free lock alone does not establish that every child stopped after a crash. If main moves, review previous work and coordinate remaining tasks before starting a fresh queue. Do not reset a checkout, rewrite the base, delete results or automatically create another queue. See the [upstream recovery instructions](preview/tools/work_queue/README.md#review-results).

If setup became stale before any work started, the owner can archive both directories together after confirming zero jobs were ever started, the runner is idle and paused, and the new base is reviewed. Keep the archive private and run setup again. Never use this shortcut on a queue with job folders.
