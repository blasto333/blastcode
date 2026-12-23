# Connect AI and open a draft PR

Two staff members arrive before the guests. The ticket app crashes when it tries to count their seats. Blasto can ask AI for one change, test it and open a draft pull request (PR) on GitHub. You decide whether to merge it.

Use Rust 1.88+, a native linker and Node.js 22+. In the [Blasto source folder](https://github.com/blastoinc/blasto), build the CLI and put it first in this terminal’s search path. These commands use Bash.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
export PATH="$PWD/target/release:$PATH"
blasto --help
```

Look for `connect` and `--auto-pr` in the help. Use your own practice project for the steps below.

## Save a model choice

For local AI, start [Ollama](https://ollama.com/) and choose a model you installed. For example, if you have Qwen, run this once.

```sh
blasto connect ai ollama qwen2.5-coder:7b
```

Prefer [a hosted model](https://blasto.dev/docs/fix.md)? Replace `MODEL_ID` with a model you can use. Pick one provider and set its key through your environment or secret manager.

- OpenAI uses `OPENAI_API_KEY` and `blasto connect ai openai MODEL_ID`.
- Anthropic uses `ANTHROPIC_API_KEY` and `blasto connect ai anthropic MODEL_ID`.
- Google uses `GEMINI_API_KEY` and `blasto connect ai gemini MODEL_ID`.

Blasto saves only the provider and model in `~/.blasto/ai` on your computer. Run setup again to change them. Never paste keys into commands or files. Setup makes no AI request.

Add `--configured` to `fix`, `suggest-tests` or [generate](https://blasto.dev/docs/generation.md) to use your saved choice. Without that flag, those commands ignore it. The source preview of [`blasto spec describe`](https://blasto.dev/docs/cli.md#describe-an-app-from-its-specs) uses your saved choice without a flag and sends it your spec files. Hosted requests may cost money. Check permission to share code first.

## Ask for a test idea

Save this working example as `tickets.blasto` in your practice project. Three guests and one staff member need four seats.

```blasto
function seats(guests: u32, staff: u32): u32 {
    return guests + staff;
}

test(seats(0, 2) === 2);
test(seats(3, 1) === 4);

function main(): void { console.log(seats(3, 1)); }
```

```output
4
```

```sh
blasto test tickets.blasto
blasto suggest-tests tickets.blasto --function seats --configured
```

The first command runs the tests locally. The second sends only the function signature to your model. It might suggest `test(seats(2, 0) === ?);`. You supply the answer. Two guests without staff need two seats. For the repair, choose a separate example yourself. Five guests and four staff need nine seats. Save this one line in `../seats.tests`, outside your repository.

```text
test(seats(5, 4) === 9);
```

## Preview a repair

In your practice copy, change `guests + staff` to `guests - staff`. The first test now tries to calculate zero minus two. A seat count cannot be negative, so the calculation stops.

```sh
blasto fix tickets.blasto --function seats --configured --hidden-tests ../seats.tests
```

Blasto reproduces the crash on your computer and in WebAssembly (WASI). It sends the function signature, calculation and one failing example to the model. It checks the proposed change against all three tests on both targets. The separate test stays local. Look for `guests + staff` in the preview. Your file stays unchanged.

## Review a draft before sending

For either PR option, use Git and [GitHub CLI](https://cli.github.com/). Run this in a terminal. GitHub CLI checks your sign-in and opens a browser if needed. It manages your credentials.

```sh
blasto connect github
```

- Use a personal github.com repository you own. Work at its root on the default branch `main`, with one GitHub `origin`.
- For this exercise, commit the broken file only in a disposable practice repository. Your local `main` commit and file must match GitHub exactly. Keep the example out of production.
- Use one short calculation and at least one separate test with different inputs. Leave out `--apply`, `--isolate` and `--json`.
- Choose **one** PR command. Each starts a fresh check and can request another AI suggestion.

```sh
blasto fix tickets.blasto --function seats --configured --hidden-tests ../seats.tests --pr
```

Inspect the calculation and destination. Press Enter to cancel or type the displayed `OWNER/REPO` to create a branch and draft. By this point the model request has already happened. You can also replace `--configured` with [a saved reply](https://blasto.dev/docs/repair.md) for this exact file.

## Let a reproduced crash open a draft

**This command skips the confirmation prompt.** Replace `OWNER/REPO` with the exact owner and repository from your GitHub origin. Use it only on your trusted machine, outside CI.

```sh
blasto fix tickets.blasto --function seats --configured --hidden-tests ../seats.tests --auto-pr OWNER/REPO
```

- This runs once. It requires one arithmetic crash in a direct test of a short calculation. Use `--pr` for a wrong answer without a crash. Slow responses and server errors alone cannot trigger Auto PR.
- Blasto checks ownership and looks for a previous Auto PR before asking AI. It records one attempt per repository and `main` commit in your user settings, even if the model request fails.
- Both PR modes leave your local file alone. GitHub checks may run. Blasto never merges or deploys the change. Check GitHub for an existing branch or draft if submission fails.

Read the change and check every review and test before merging. Always require human approval for sensitive behavior such as payments, permissions and sign-in.
