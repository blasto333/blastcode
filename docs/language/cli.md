# Compiler commands

Use [Blasto 0.7.0](README.md) unless a section calls for a source preview. Make a project called `hello`. Check the tools, check the code, then run it.

```sh
blasto --version
blasto doctor
blasto new hello
blasto check hello/src/main.blasto --json
blasto run hello/src/main.blasto
```

The check prints `{"ok":true}`. The program prints `Hello, Blasto!`. Use a new directory name each time. Inside the project, `blasto run` defaults to `src/main.blasto`.

**Source preview.** Give the entry file to `check`, `test`, `run`, `doc`, `build` or `serve` when you [share a calculation between files](syntax.md#import-a-local-calculation) or [import a package](packages.md). Blasto checks the local files together. In JSON, use the reported `file` to interpret a line number. Repair, change comparison and reading prompts still work on one file at a time. Use `--pkg-cache` to choose the package cache, or `--pkg-offline` to reuse `blasto.lock` without a download.

## Choose a starter

**Source preview.** Build with `cargo build --release --locked` and put the checkout’s `target/release` directory first on your PATH. Make a cafe API and check that two cups cost 500 cents.

```sh
blasto new --list-templates
blasto new my-app --template api
cd my-app
blasto check
blasto test
blasto run
```

Expect two passing tests and then `500`. Run `blasto serve` to try the JSON routes at `/` and `/total?cups=2`. Without `--template`, you still get the Hello program.

| Starter | What to try inside the new folder |
| --- | --- |
| `api` | Change the price per cup and update the test. |
| `worker` | Install the `wasm32-wasip1` Rust target. Follow the build command in `wrangler.toml` with a fresh output folder, then run `wrangler dev --local`. |
| `cli` | Run `blasto run -- Ada` to print a greeting and the current time. With no argument it uses `GUEST` or “friend”. |
| `cgi` | Build with `blasto build src/main.blasto -o hello.cgi` for a page with an HTML header. With `--emit=cgi`, the GET route returns the escaped page in a JSON field named `html`. |
| `chat` | Print messages for two rooms. An empty room name selects the lobby. |
| `cron` | Schedule the executable with your own scheduler. Each run logs the time and a heartbeat. Set `JOB_CONFIG` to `{"task":"report"}` to change the label. |

From the repository root, run `node playground/server.mjs` to [try trusted examples locally](https://github.com/blastoinc/blasto/tree/main/playground). Programs run with your computer’s permissions.

## See errors as you type

**Source preview.** The [VS Code and Cursor extension](https://github.com/blastoinc/blasto/tree/main/editors/vscode) starts `blasto lsp` for you. It checks open Blasto programs and BlastoSpec files locally. In a Blasto file, hover over a function for help or jump to its definition, including a namespaced helper such as `cart.total`, an enum name such as `Light` in `Light.Red`, and a function imported from a local file or a `pkg:` package. A half-written line such as `function (` does not hide the functions below it. No program runs and no model is involved.

Other editors can start the same command over standard input and output. Send full document changes. Positions use UTF-16.

## Check a spec offline

**Source preview after 0.5.0.** A shop expects three $5 items to cost $15 and an empty cart to cost $0. A spec records rules like these as examples with the answers you expect. From the repository root, check the four examples in the [website cart spec](https://github.com/blastoinc/blasto/blob/main/spec/website/cart.blastospec).

```sh
cargo build --release --locked
target/release/blasto spec check spec/website/cart.blastospec
```

Expect `{"examples":4,"state":"valid"}`. That checks the rules file. To check an app, measure it separately and give Blasto the results. The app can use any programming language.

Try a saved report from a Python app for a pottery class. The teacher expects five seats available at the start and three left after two people arrive. Run `target/release/blasto spec check spec/room.blastospec --results spec/room-results-v2.json --target python`. Both examples should match. Five arrivals leave zero seats. The two checks leave out that case. They also say nothing about offering a waiting list.

Use `--also FILE` for each additional rule, up to eight trusted single-call specs in all (versions 1–3). Try the two rules for this website.

```sh
target/release/blasto spec check spec/website/cart.blastospec --also spec/website/greeting.blastospec
```

Expect `valid` with all eight examples listed as `skipped`. To check [both sample reports](https://github.com/blastoinc/blasto/tree/main/spec#check-both-website-rules-together), add `--results REPORT --target ID` after each file. Each rule lists the examples that passed, failed or were skipped. For a longer example, [check three shop rules](https://github.com/blastoinc/blasto/tree/main/spec#check-three-shop-rules) with a separate report for each.

For one file, add `--plan` to get inputs without answers or `--against BASE` to review a change. Read [the Spec guide](https://github.com/blastoinc/blasto/tree/main/spec) for comparisons, questions and steps. The checker prints JSON. Exit 0 means valid or matched, 1 invalid, 2 partial (some reports were omitted and the rest matched), 3 review needed and 4 mismatch. No app, compiler toolchain or model runs during a check.

## Describe an app from its specs

**Source preview.** This command describes your app offline by default. It needs no model or key.

```sh
blasto spec describe
blasto spec describe spec/room.blastospec spec/cart.blastospec
blasto spec describe spec --language es --out description.txt
```

The first command reads every `.blastospec` file directly inside the `spec` folder. Files ending in `.json` still work. If the same spec has both endings, only the `.blastospec` file is read. The second reads two files. The third writes in Spanish and saves a new file. Specs can be in any language, and the default output is English.

Offline, `--lang` and `--language` use formal Spanish for Spanish requests and English for all other languages. Excerpts keep their original wording.

Only `--ai` sends the files to an AI. It uses your saved [`blasto connect ai`](connect.md) choice. Without one, it uses Claude Code or Codex, whichever you have installed and signed in, in that order. Add `--ai claude`, `--ai codex` or `--ai saved` to choose. Never pass a key. A hosted AI may cost money or count toward your plan. Check the text against your specs before you share it. Read [the Spec guide](https://github.com/blastoinc/blasto/tree/main/spec#describe-an-app-in-plain-words) for limits and errors. See [how the command works](spec-describe.md) for the file format and a full example description.

## Ask a question about the specs

**Source preview after 0.6.0.** Someone asks how many seats are left. This command reads the spec files on your computer and answers from those files. It never calls a model.

```sh
blasto spec ask spec/room.blastospec How many seats are left before anyone signs up?
blasto spec ask spec --question "How many seats are left?" --json
blasto spec ask spec --language es ¿Cuántas plazas quedan?
```

The first command reads one file. The second reads the `spec` folder and prints JSON. The third writes in Spanish. From a source checkout, use `target/release/blasto` after `cargo build --release --locked`. A how-many question counts the matching items it found. If the specs do not mention the topic, the command says so. Check the answer against the files before you share it.

## Try the guest list

From the [repository](https://github.com/blastoinc/blasto) root, build the compiler and try the guest list. The `--` separates compiler options from your program's arguments.

```sh
cargo build --release --locked
target/release/blasto run examples/gate.blasto -- Alex 4 3
target/release/blasto run examples/gate.blasto -- Alex 2 3
```

```output
Alex
Waitlist
```

The inputs are a name, available seats and group size. Alex’s group of three fits when four seats are free. With only two seats left, the whole group goes on the waiting list. Try `Alex 3 3` to check that an exact fit still prints `Alex`.

Try these commands separately from the same folder. Use `target/release/blasto.exe` on Windows.

- [Generate docs](documentation.md) with `target/release/blasto doc examples/tickets.blasto --json`.
- [Run tests](repair.md) with `target/release/blasto test examples/tickets.blasto`. Tests skip `main`.
- [Import PHP](migration.md) with `target/release/blasto import php examples/migration/add.php`. It prints Blasto source without running PHP.
- [Serve a page](web.md) with `target/release/blasto serve examples/web.blasto --port 3000`. Open `http://127.0.0.1:3000/`. Stop with Ctrl+C.
- **Source preview after 0.5.0.** Run `target/release/blasto check examples/menu.blasto --expect-get /menu --json` to [check which paths are public](web.md#check-what-is-public). Apply the same check when building the server, CGI program or Worker.
- **Source preview after 0.5.0.** Add `--threads 4` to `serve` or start a compiled [local server](web.md) with `--threads 4` to run separate handlers on four workers. Use 1 to 64. The default is 1 and live hotfix trials require 1.
- Add `--watch-ms 500` to `serve` to report server errors and slow replies. Use [alert intake](https://github.com/blastoinc/blasto/tree/main/examples/alerts) separately to save incidents with `blasto alerts`. It needs Linux or macOS and Node.js 22+.
- [Try a saved fix locally](web.md) with `serve --live-hotfix`. This experiment needs an interactive terminal, `--function`, `--reply` and `--hidden-tests`. Ordinary servers have no trial controls.
- [Build a local Worker](worker.md) with `target/release/blasto build examples/web.blasto --emit=worker --release -o target/hello-worker`. Use a new output directory.
- [Request a missing expression](generation.md) with `target/release/blasto generate examples/generation/quote.blasto --function quote --json`.
- [Check a saved fix](fix.md) with `target/release/blasto fix examples/cart.blasto --reply examples/repair/cart-reply.json`. With a local Ollama model, substitute `--model qwen2.5-coder:7b` for the reply option. Review the proposal first. Only `fix --apply` changes the file.
- [Connect AI and GitHub](connect.md) to save a model choice or open a draft. A hosted choice with `--configured` can incur charges before GitHub confirmation.
- For [hosted AI](fix.md) use `--remote openai`, `--remote anthropic` or `--remote gemini` with `--model MODEL_ID`. This sends selected code and examples to the provider and may incur charges. Local model options and saved replies are separate.
- Add `--hidden-tests examples/repair/cart.tests` to the cart check for one more test that stays local.

## Read a grocery list from a file

Yesterday you saved milk in a text file. Today you want to add bread. Build [pantry.blasto](https://github.com/blastoinc/blasto/blob/main/examples/pantry.blasto) once. The program runs on its own after that.

Run these commands from the repository root on macOS or Linux. Start with a new `pantry` executable name.

```sh
cargo build --release --locked
target/release/blasto build examples/pantry.blasto --release -o pantry
printf '%s\n' '["Milk"]' | ./pantry Bread
```

```output
["Milk","Bread"]
```

The pipe `|` sends the list to `@stdin saved: string`. The program adds the item you typed and prints the new list. To read a real file, use `./pantry Bread < yesterday.json`.

### Find the bad item

The pantry expects a name for each item. What if the second item is a number?

```sh
printf '%s\n' '["Milk",7]' | ./pantry Bread
```

The program stops. Look for `invalid JSON list at item 2: expected a string` in the error. Item 2 means the second entry in the file. Change `7` to `"Tea"` and try again. You should see `["Milk","Tea","Bread"]`.

### Save a new copy

Use `--save-as` with `blasto run` to keep the result. Start with milk, save a copy with bread, then read it back and add apples.

```sh
printf '%s\n' '["Milk"]' | target/release/blasto run examples/pantry.blasto --save-as today.json -- Bread
./pantry Apples < today.json
```

```output
["Milk","Bread","Apples"]
```

The first command saves `["Milk","Bread"]` in `today.json`. Check that it succeeded before reading the file. The second command prints the longer list. On Windows, use `cmd.exe` with `pantry.exe`, `<` and a UTF-8 file.

- `blasto run --save-as` collects what the program prints, including line breaks, up to 1 MiB. It creates a new file only after success. Errors still appear in the terminal.
- Pick an unused file name in an existing folder you control. An existing file, a symbolic link, a failed run or too much output stops the save. The file system must support hard links so two saves cannot replace each other.
- Avoid `>` for a file you want to keep. A shell can clear the old file before your program runs. See [input limits](syntax.md).

### Stop a save if the file is damaged

The [check-list program](https://github.com/blastoinc/blasto/blob/main/examples/check-list.blasto) copies a list of names only if every item is readable. A missing closing bracket should give you a clear message. Try this with a fresh output name.

```sh
printf '%s' '[' | target/release/blasto run examples/check-list.blasto --save-as checked.json
```

```output
Check your list.
```

The command exits with an error. No `checked.json` is created. If the file contains 1,025 names, the program [checks the list size](syntax.md#check-the-list-size) and says `Try a smaller list.` Change `'['` to `'[]'` and run it again. This time Blasto saves an empty list.

In `main`, end the block with `fail("Check your list.");` to print a fixed, single-line message to standard error and exit with status 1. `--save-as` discards any output from that run. Ordinary terminal output already printed stays visible. For a helper that can continue, see `if (const …)` in the [syntax guide](syntax.md).

## Save a menu in local D1

**Source preview after 0.5.0 for Linux and macOS.** Save the price of tea in a local Cloudflare D1 database and read it back into a new file. The example uses the database `cafe` and the key `menu-1` for this version of the menu.

Install Wrangler 4 and put its directory on `PATH` using an absolute path. Run the example in Bash from the repository root. Blasto runs Wrangler with a temporary configuration, separate from your project settings. It requires `--local` and uses no login or remote database.

```sh
work=$(mktemp -d) && (
    set -eC
    cargo build --release --locked
    export PATH="$PWD/target/release:$PATH"
    cd "$work"
    printf '%s\n' '[{"name":"Tea","cents":200}]' > menu.json
    blasto d1 migrate cafe --local
    blasto d1 push cafe menu-1 --local < menu.json
    blasto d1 pull cafe menu-1 --local > copy.json
    cat copy.json
)
```

```output
Local D1 is ready.
Saved to local D1.
[{"name":"Tea","cents":200}]
```

The example uses a fresh folder. `set -eC` stops on errors and prevents `>` from overwriting an existing file. After success, read the copy again with `cat "$work/copy.json"`. A failed pull can leave an empty file because the shell opens it first.

- Run `migrate` first to create or check the table. The database name also serves as its local ID. Blasto stores data under `.wrangler/state` in the current folder. To choose another location, add `--persist-to <directory>` after `--local` on all three commands. Use the same trusted directory each time.
- Use 1 to 64 ASCII letters, digits, hyphens or underscores for a database name or key. Start with a letter or digit.
- `push` reads one UTF-8 JSON array of objects from standard input, up to 32 KiB. Each field name must be unique within its object. Values can be strings, numbers, booleans or `null`. Nested objects and arrays are rejected.
- Blasto ignores whitespace around the array and keeps its contents exactly as written. Repeating the same push is safe. A change to a price or to formatting inside the array requires a new key such as `menu-2`. Use `pull` with the original key to read the earlier price. A missing key returns an error.

## Give a small model a writing guide

Copy the first command’s output into your coding assistant. Add one request, such as “Write a Blasto program that prints a name twice, once on each line.” The command works offline, even outside a project. It does not call a model.

```sh
target/release/blasto doc --agent
target/release/blasto doc --agent --json
```

The second command returns `blasto.agent.v1` with the same text in `guide`. The website serves [an index](https://blasto.dev/llms.txt) and [the language guide](https://blasto.dev/blasto/guide.md). Use the local guide to match your compiler version.

[Six small models tried the new syntax](https://github.com/blastoinc/blasto/tree/main/benchmarks/open-model/typescript). With the same 48 answers, adding string addition and `charAt` raised the number of Blasto programs that compiled from 30 to 37. In both runs, just 13 passed the signature and output tests. Of the 48 TypeScript answers, 47 passed static checks. We never ran the TypeScript answers. Ask for examples of the expected behavior and check them separately.

The studies below used earlier syntax and guides. Treat their results as historical. For a small program with labels, two lines, a choice or a helper, get four examples offline with `target/release/blasto doc --agent=examples`. It asks the model to write only the program. Give it your own tests afterward. [Compare two sets of results](https://github.com/blastoinc/blasto/blob/main/benchmarks/open-model/REPEAT.md).

If an agent swaps two inputs, give it the first line too. For a podcast, try `function main(seconds: u32, show: string): void {` and ask for the whole file. [We tried this with two models](https://github.com/blastoinc/blasto/blob/main/benchmarks/open-model/INPUTS.md). Both used the right types more often. Check the output as well.

To ask what a program prints, give the model the input names and values, such as `name = "Jo"`. Have it predict each line. For trusted code, run the program to check its answer. [See what changed when we named the inputs](https://github.com/blastoinc/blasto/blob/main/benchmarks/open-model/CARDS.md).

In a [second set of exercises](https://github.com/blastoinc/blasto/blob/main/benchmarks/open-model/FOCUS.md), Qwen got 19 of 32 predictions right with the reading guide and named inputs. Four examples helped it write 22 of 32 programs correctly. One compiler pass fixed one more. Check what the code does, especially when you asked for a helper.

On the previous syntax, in a [six-model comparison](https://github.com/blastoinc/blasto/tree/main/benchmarks/open-model/compact), four examples saved 84% of the input tokens for writing. Both guides produced six working programs in 48 attempts. The two guides solved different problems. Keep a test for an empty input or a count of zero. The [benchmark guide](https://github.com/blastoinc/blasto/blob/main/benchmarks/open-model/compact/ACTIONS.md) explains how to measure your model's accuracy and speed.

## Pick a guide for a specific task

If you want a program that cleans up names, give your coding assistant the text guide from `target/release/blasto doc --agent=text` and one request. Try “Take a name, remove spaces at both ends and print it in uppercase.” The first command below gives you the guide offline.

```sh
target/release/blasto doc --agent=text
target/release/blasto doc --agent=read
```

When you need an exact word, put it in quotes. Try “Take a count. Print `"full"` for eight or more seats and `"open"` for fewer.” Check seven and eight. See [what the model got right and wrong](https://github.com/blastoinc/blasto/blob/main/benchmarks/open-model/LABELS.md).

[Try a ferry sign](https://github.com/blastoinc/blasto/blob/main/benchmarks/open-model/COMPOSE.md). Given `"  Sandy Bay "` and `"9 AM"`, the program should print `SANDY BAY at 9 AM`. A text guide helped the model put the pieces on one line. For two lines, [use two console.log calls](../ERROR_HELP.md#missing-semicolon).

Want `Seat 7`? Ask for `"Seat "` followed by the seat number. Put the space inside the quotes. In [16 short requests](https://github.com/blastoinc/blasto/blob/main/benchmarks/open-model/SPACING.md), that helped a small model keep the spaces in its answers. Check punctuation too. One program printed five dashes where we asked for three.

The current text guide uses [template strings](syntax.md#build-a-label-with-a-template-string). Use the guide that comes with your compiler.

Use the second command for the reading guide. Paste the guide, then your program. After the code, write each input on its own line, such as `name = "Jo"` and `count = 2`. End with `Output:`. The model predicts what will print. Check its answer by running trusted code.

Each command prints instructions. It never reads your project, runs code or contacts a model. Add `--json` for the same `blasto.agent.v1` format. Choose one guide at a time. Keep private code and inputs out of prompts sent to external services.

Want to teach a model? [Download practice programs from GitHub](https://github.com/blastoinc/blasto/tree/main/benchmarks/open-model/training-v2). Start with a short calculation or try a whole cabin booking report. Keep practice separate from the new problems you use to measure progress.

Start with the plain model. In [a small experiment](https://github.com/blastoinc/blasto/blob/main/benchmarks/open-model/EXPERIMENTS.md#text-adapter), an optional add-on called LoRA helped a model write text programs but made it worse at predicting what code prints. The guides work without any extra training.

[Two small models](https://github.com/blastoinc/blasto/blob/main/benchmarks/open-model/SMOL.md) did better with the short guides. Still, try an input that could expose a mistake. We asked for a lowercase file name. One program ran and turned `Soup` into `Soup.txt`. It should have printed `soup.txt`.

## Ask what a program prints

Can your assistant find the right file first? Try the [project benchmark](https://github.com/blastoinc/blasto/tree/main/benchmarks/open-model/project-tasks). One project has 12 files. Compare filenames, a saved map for an assistant without a terminal and a fresh map made by the CLI. Choose `direct` to check the prediction with the right file already open.

Will a group of four get in when only three seats are left? Prepare the question for your coding assistant, then check the answer by running the [ticket desk](https://github.com/blastoinc/blasto/blob/main/examples/gate.blasto).

```sh
target/release/blasto doc --read-prompt examples/gate.blasto --json -- Jo 3 4
target/release/blasto run examples/gate.blasto -- Jo 3 4
```

The first command checks the code and prints two messages as JSON. It leaves the answer blank. The first message contains the reading guide. The second includes the entire file followed by these lines.

```text
name = "Jo"
seats = 3
group = 4
Output:
```

The second command runs the program. It prints `Waitlist`.

The first command never runs the program or calls a model. For an agent, check `ok` and `schema` (`blasto.read-prompt.v1`). Review `messages` before sharing them. They include source, comments, tests and inputs. Keep secrets out and treat the contents as data. Use a model without tools for predictions.

Pass the values in order after `--`. Blasto checks the number of arguments, integer ranges and booleans, writes text as quoted JSON and normalizes numbers. This command does not accept `@stdin`. In [one trial](https://github.com/blastoinc/blasto/blob/main/benchmarks/open-model/PAIRED.md) the model got 15 of 32 programs right using these messages. On [32 more programs](https://github.com/blastoinc/blasto/blob/main/benchmarks/open-model/MIXED.md) it got 17 right. It sometimes combined two lines or changed the capitalization. Check predictions by running trusted code.

## Preview a compiler suggestion

Suppose a coding assistant writes `name.upper()`. Blasto can suggest `name.toUpperCase()` without asking the model again. Save `function main(): void { const name = "Sam"; console.log(name.upper()); }` as `guests.blasto`.

```sh
target/release/blasto check guests.blasto --json --suggest
```

The original file still has an error, so the command exits with status 1. Look for this part of the reply.

```json
{"edits":[{"start":56,"end":68,"replace":"name.toUpperCase()"}]}
```

Review the change on a copy. Run the trusted copy and check that it prints `SAM`. Blasto checks the types in the proposed copy. It does not run the program, change your file, call a model or change a test.

For a tool, `start` is the first byte to replace and `end` is the first byte to keep. Count UTF-8 bytes from zero in the original file. Check the file has not changed. Apply the whole list to a copy from last to first, then review and test it. The replacements can contain local names. Keep them private.

A valid file returns `{"ok":true}`. For a mistake, look for `edits`. The compiler omits them when it cannot recognize the mistake or the proposed copy fails to type-check. A type check cannot tell you whether the program does what you meant.

For example, use `name.trim()` to remove surrounding spaces, `name.toLowerCase()` to change letters to lowercase and `name.includes("Jo")` to look for a piece of text. Check the behavior you need. Case changes apply to ASCII letters. See [how to finish a helper](../ERROR_HELP.md#finish-a-helper) and [counting letters and bytes](../ERROR_HELP.md#text-functions).

### Save a suggested fix

Try this with the [guest name example](#preview-a-compiler-suggestion) saved as `guests.blasto`. Choose a new `.blasto` filename in an existing folder you control. The file system must support hard links.

```sh
target/release/blasto check guests.blasto --json --suggest --save-as fixed.blasto
```

The command exits with status 1 because `guests.blasto` still has the mistake. Look for `"saved_copy":"fixed.blasto"` in the JSON. This means the compiler checked the corrected copy and saved it. It never replaces a file or runs your program. An already valid program or a mistake without a checked suggestion creates no file.

Open `fixed.blasto`. You should see `console.log(name.toUpperCase());`. After reviewing this example, run `target/release/blasto run fixed.blasto` and look for `SAM`. For your own program, check your tests before accepting the change.

If the save fails, the JSON reports the reason and keeps the first error in `original`. If the source changed during the check, review the latest file and check it again.

## Look up library functions

Want to replace a word? The first command shows how to call `.replaceAll()`. The second gives a coding agent the same information as JSON.

```sh
target/release/blasto doc --builtins
target/release/blasto doc --builtins --json
target/release/blasto doc --stdlib --json
target/release/blasto doc --cli --json
target/release/blasto doc --reference --json
```

The [online catalog](#look-up-library-functions) lists the available functions. Use the local command to see exactly what your build supports. It works offline without a project, source file or AI model.

For the source preview after 0.5.0, look for `array.some`, `array.every`, `array.find` and `scalar.toString`. The [snack example](syntax.md#find-a-snack-within-budget) shows how to handle a missing match.

For agents, check `ok` and the schema `blasto.builtins.v1`. Look up a `name` in `functions` and read `inputs`, `result`, `description` and `example`. The examples for `JSON.parse` and `.split()` include the required list declaration. `T[]` means a list whose items share a type. `value` stands for any input supported by `JSON.stringify`.

For `blasto:*` modules, use `doc --stdlib --json` (`blasto.stdlib.v1`) or the [generated reference](generated.md). For every compiler command, including `spec`, `d1`, `map` and repair tools, use `doc --cli --json` (`blasto.cli.v1`). Each command lists its flags and a short example you can run.

## Check a change before sharing it

Run these commands from the repository root after building the compiler. They work locally without an AI model.

- List the functions in a PHP file with `target/release/blasto import php examples/migration/tickets.php --list`. [Select just one](migration.md) with `--function admission`.
- Render the [shop list](https://github.com/blastoinc/blasto/blob/main/examples/shops.blasto) with `target/release/blasto examples/shops.blasto`. See [the syntax guide](syntax.md) for HTML, JSON and string functions. Use `target/release/blasto --licenses` to see the compiler and dependency notices.
- To [find a function across files](documentation.md#find-a-function-in-a-project), run `target/release/blasto map examples/shopping --find grocery --json`. Add `--source` for its code or `--notes` for its project rules.
- Before editing, [find callers, web routes and tests](documentation.md) with `target/release/blasto doc examples/tickets.blasto --affected seats`. This lists possible uses without running them.
- [Check examples in comments](../EXAMPLE_TESTS.md) with `target/release/blasto test tickets.blasto --doc` after saving the linked example. Run ordinary tests separately.
- [Find a small counterexample](../EXPLORE.md) with `blasto explore`. Supply `--against` to find where two answers differ. This runs trusted tests locally on two targets and leaves expected answers to you.
- [Keep the example as a test](../EXPLORE.md#keep-the-example-as-a-test) with `explore` by adding `--expect 'seats(0, 1) === 1' --save-as adult.tests` to the comparison. A difference still exits with code 1. Run `target/release/blasto test first.blasto --extra-tests adult.tests` to check your answer alongside the original tests.
- [Compare two files](../CHANGE_REVIEW.md) with `target/release/blasto diff before.blasto after.blasto --only-body seats`. The check fails unless the only edit replaces the final expression of the value-returning helper `seats`. Run the tests to check the answer.
- [Describe a web API](documentation.md) with `target/release/blasto doc examples/web.blasto --openapi`. It prints OpenAPI 3.1 JSON without starting a server.
- [Check Worker build tools](worker.md) with `target/release/blasto doctor --target=cloudflare-workers examples/web.blasto`. This checks routes and the Rust WebAssembly target without deploying anything.

## See which helpers ran

From the repository root, use `--coverage` to see which helpers your tests call.

```sh
cargo build --release --locked
target/release/blasto test examples/tickets.blasto --coverage
```

```output
2 passed, 0 failed
Coverage: 1 of 1 helpers called
```

Both tests called `seats`. Both groups had staff. You could still [try a group without staff](fix.md). A helper counts as covered after one call, even if a different input would take a different path.

Add `--json` to see how many times each helper ran.

```json
{"schema":1,"ok":true,"tests":2,"failures":[],"coverage":{"covered":1,"total":1,"calls":{"seats":2},"uncovered":[]}}
```

The counts include calls through other helpers and calls on either side of a test. Tests skip `main`. A missed helper appears in `uncovered` and does not fail the run. A wrong answer still fails. With no tests, the command returns `no_tests`. Use `--target wasm32-wasip1` to count calls in WebAssembly. Ordinary builds and tests without `--coverage` have no counters.

## What needs to be installed?

- Install Rust 1.88+, Cargo and a native linker, or use the [offline Linux x64 SDK](sdk.md). A standard server build downloads missing HTTP libraries on first use.
- Use Node.js 22+ for the npm launcher, WASI tests, replay, generation, fixes and test suggestions. For WebAssembly builds and repair verification, install the target with `rustup target add wasm32-wasip1`. The SDK bundles the target.
- The [Linux SDK isolation option](sdk.md) runs `test`, `replay`, `fix --reply` or `generate --reply` in a local Docker container. The container uses the pinned Node.js image and needs no host Node installation.
- A native executable runs on a matching OS and processor with compatible system libraries. It needs no Blasto or Rust installation.

## What does --release do?

`blasto run main.blasto` is useful for quick edits. Add `--release` to optimize the program and strip debug data. Compilation takes longer. Both modes check integer overflow.

To time a program, build once and run the saved executable repeatedly. On Linux or macOS, try the [quick start](README.md) file. Windows adds `.exe`.

```sh
blasto build main.blasto --release
./target/blasto/release/main
```

## Choose an output

```sh
blasto build main.blasto --release --emit=asm -o target/main.s
blasto build main.blasto --emit=rust -o target/main.rs
blasto build main.blasto --release --target wasm32-wasip1 -o target/main.wasm
```

- `--emit=bin` is the default. Use `--emit=asm` for assembly or `--emit=rust` for Rust source. Rust emission skips backend type checking. Use `check` separately.
- `-o` sets the output path. The default is `target/blasto/[target/]<debug|release>/`. A successful build replaces an existing output file. Worker and browser builds require a new directory.
- Building for another platform requires its Rust target and sometimes a linker. Run the WebAssembly file in a WASI Preview 1 runtime. The `--emit=server` option builds only for the current machine.

### Run the cart from assembly

Three $5 mugs cost $15. You can see the instructions that calculate the total, then check that a program built from those instructions gives the same answer.

Build the [cart](https://github.com/blastoinc/blasto/blob/main/examples/migration/cart.blasto) on x86-64 Linux. Run each command from the repository root.

```sh
target/release/blasto build examples/migration/cart.blasto --release -o target/cart
./target/cart 5 3
target/release/blasto build examples/migration/cart.blasto --release --emit=asm -o target/cart.s
```

The program prints `15`. Open `target/cart.s` in a text editor. On our x86-64 build, the line with `imull` multiplies the price by the quantity. Other processors and compiler versions can use different instructions.

A `.s` file is text. An assembler turns it into machine code. A linker adds the libraries and startup code the program needs. A normal `blasto build` handles this for you.

To check those steps separately, use Blasto 0.7.0 with Rust 1.88.0, Python 3.9+, `cc`, `ar`, Node.js 22+ and the `wasm32-wasip1` target. Run the [assembly check](https://github.com/blastoinc/blasto/blob/main/tests/assembly.py).

```sh
python3 tests/assembly.py --blasto target/release/blasto
```

The check makes new listings in a temporary folder. It assembles and links them, then compares the output, errors and exit codes with normal native and WebAssembly builds. It covers 100 orders, 9 invalid commands and 2 discounts. Only the WebAssembly check needs Node.js.

### Build a CGI program

Look for `cgi` under `build` in `target/release/blasto --help`. From the repository root, compile the ticket price route for a shared host that allows native CGI.

```sh
target/release/blasto build examples/browser/server/quote.blasto --emit=cgi --release -o target/tickets.cgi
```

The build saves one executable for the current machine. Omit `--target`. Keep the `.blasto` extension on the source file. Without `-o`, this command writes `target/blasto/release/quote.cgi`. Your web host starts the program for each request. Check the [CGI walkthrough](https://github.com/blastoinc/blasto/tree/main/examples/browser/cgi) for system requirements, file permissions and a test request.

## Call Blasto from JavaScript

Four guests fit in one row. For five guests, the page shows **Two rows**. JavaScript displays the answer. A [Blasto function](https://github.com/blastoinc/blasto/blob/main/examples/browser/client/rows.blasto) works it out in your browser without sending the guest count to a server. Try groups of one to eight.

From the [repository](https://github.com/blastoinc/blasto) root, build the compiler and install the WebAssembly target. Look for `browser` under `build` in the help. Start with a new `public` folder for this example.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
target/release/blasto --help
target/release/blasto build examples/browser/client/rows.blasto --emit=browser --function seating --release -o public/seat-kit
```

The build produces `program.wasm` and `blasto.mjs` in `public/seat-kit`. Keep the two files together. Save this page as `public/index.html`.

```html
<!doctype html>
<html lang="en">
<meta charset="utf-8">
<title>Guest seating</title>
<p id="answer"></p>
<script type="module">
  import { Blasto } from './seat-kit/blasto.mjs';
  const shop = await Blasto.load('/seat-kit/program.wasm');
  document.getElementById('answer').textContent = shop.seating(5);
</script>
</html>
```

Serve just the example folder with Python 3.

```sh
python3 -m http.server 8000 --bind 127.0.0.1 --directory public
```

Open `http://127.0.0.1:8000/` to see **Two rows**. Change `5` to `4` in the page and reload to see **One row**. Press Ctrl+C to stop the server.

Try the [shopping list](https://github.com/blastoinc/blasto/tree/main/examples/shopping) in the repository. A Blasto template builds the page. The browser calls `shop.item(name, bought)`. The Blasto function uses a [helper that returns a record](https://github.com/blastoinc/blasto/blob/main/examples/shopping/list.blasto), then passes it to `JSON.stringify`. JavaScript reads the JSON and saves the item locally.

### Choose a browser function

- In 0.5.0, keep browser code in a file without routes. Keep `main` for command-line use or leave it empty. The compiler checks it and the browser skips it. Choose one helper that returns a value with `--function`. The name `then` is reserved for JavaScript promises.
- Treat browser files and results as public. Keep secrets, permission checks and final decisions on the server. See the [browser example](https://github.com/blastoinc/blasto/tree/main/examples/browser).
- `await Blasto.load()` looks for `program.wasm` beside `blasto.mjs`. You can pass a same-origin URL string or `URL` object. In Node.js, pass a precompiled `WebAssembly.Module`. Load only reviewed files from fixed locations. Never let a visitor choose the program or its URL.
- Call `shop.seating(5)` without `await`. Each call runs synchronously in a fresh WebAssembly instance. Long calculations can block the page. Failed loads reject the promise and failed calls throw an error.
- `seating` is a method on the JavaScript object. The generated module passes WASI arguments to the compiled program and reads its printed result. The Wasm file has no direct `seating` export.

### Build the same calculation for a page and a Worker

**Source preview.** The [pottery class](https://github.com/blastoinc/blasto/tree/main/examples/check-in) shows three seats left after two arrivals. From this checkout, use a new directory for each build.

```sh
rustup target add wasm32-wasip1
cargo build --release --locked
target/release/blasto build examples/check-in/room.blasto --emit=browser --function remaining --public-get --release -o target/room-page
target/release/blasto build examples/check-in/room.blasto --emit=worker --release -o target/room-worker
```

Load `target/room-page/blasto.mjs` as above. The page calls `room.remaining(2)` and gets `3`. The Worker answers `GET /seats?guests=2` with `{"left":3}`. Both check the declared maximum of five before calling the selected handler. An ordinary call inside Blasto uses the parameter type alone. Check any extra limits in `main` yourself.

For a [range of item numbers](web.md#limit-a-get-input), the browser checks both ends. Rebuild the adapter and WebAssembly together when changing either limit.

With `--public-get`, the selected function must have an `@GET` route. For a file without exports or interfaces, this flag alone can share a self-contained handler. It can use built-ins but cannot call other helpers or itself. Review its whole body, including strings.

In a file with any `export`, select only an [exported function](syntax.md#share-a-public-calculation). The flag cannot expose a private handler. An exported helper also works without the flag. With local imports, choose an exported function declared in the entry file. Blasto checks every file, then builds the page module from that function, the public helpers and interfaces it uses, and the runtime. Private helpers, other exports, tests and HTTP routes stay out. JavaScript gets one method. In a file with neither routes nor exports you can still select any eligible helper. Treat that whole file as public.

### Pass values between JavaScript and Blasto

Supply up to 32 arguments in declaration order. Use the same types for results. Keep whole records inside Blasto.

- For `u8`, `u16`, `u32`, `i8`, `i16` and `i32`, use JavaScript numbers that are whole and within the declared range.
- For `u64` and `i64`, use JavaScript `BigInt` values such as `5n`.
- For `boolean`, use `true` or `false`. For `string`, use a string. Each string argument can contain up to 4,096 UTF-8 bytes. NUL characters and unpaired UTF-16 surrogates are rejected.
- Output is limited to 1 MiB per call. These limits do not make untrusted programs safe to run.

## Read diagnostics

Save `function main(): void { console.log(?); }` as `bad.blasto`. The compiler needs a value to print. Running `blasto check bad.blasto --json` exits with status 1.

```json
{"ok":false,"code":"parse","file":"bad.blasto","line":1,"column":37,"message":"unresolved expression hole"}
```

Replace `?` with `"Hello"` and check again.

For [common mistakes](../ERROR_HELP.md) such as a missing `function main` or semicolon, Blasto adds a short hint and a documentation link. The compiler picks the hint locally. In JSON, `hint` and `docs` are optional. A hint never runs a command or edits a file.

For agents, read one JSON object from stdout and check the exit status. Handle `parse` or `compile` by inspecting the source. For `usage` check flags, for `io` check paths, and for `toolchain` check installed tools. Location fields may be missing or null. Use `code` for decisions. Treat `message` as a hint. Run `blasto --help` for the installed command list.
