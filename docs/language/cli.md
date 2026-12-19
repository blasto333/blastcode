# Compiler commands

Make a project called `hello`. Check the tools, check the code, then run it.

```sh
blasto --version
blasto doctor
blasto new hello
blasto check hello/src/main.blasto --json
blasto run hello/src/main.blasto
```

The check prints `{"ok":true}`. The program prints `Hello, Blasto!`. Use a new directory name each time. Inside the project, `blasto run` defaults to `src/main.blasto`.

## Try the guest list in 0.4.0

From the [repository](https://github.com/blasto333/blasto) root, build the preview and try the guest list. The `--` separates compiler options from your program's arguments.

```sh
cargo build --release --locked
target/release/blasto run examples/gate.blasto -- Alex 4 3
target/release/blasto run examples/gate.blasto -- Alex 2 3
```

```output
Alex
Waitlist
```

The inputs are a name, available seats and group size. The helper compares the counts to get a `bool`. Its `if` and `else` choose the name or `Waitlist`.

Try these commands separately from the same folder. Use `target/release/blasto.exe` on Windows.

- [Generate docs](https://blasto.dev/docs/documentation.md) with `target/release/blasto doc examples/tickets.blasto --json`.
- [Run tests](https://blasto.dev/docs/repair.md) with `target/release/blasto test examples/tickets.blasto`. Tests skip `main`.
- [Import PHP](https://blasto.dev/docs/migration.md) with `target/release/blasto import php examples/migration/add.php`. It prints Blasto source without running PHP.
- [Serve a page](https://blasto.dev/docs/web.md) with `target/release/blasto serve examples/web.blasto --port 3000`. Open `http://127.0.0.1:3000/`. Stop with Ctrl+C.
- In Blasto 0.4.0, add `--watch-ms 500` to `serve` to report server errors and slow replies. Use [alert intake](https://github.com/blasto333/blasto/tree/main/examples/alerts) separately to save incidents with `blasto alerts`. It needs Linux or macOS and Node.js 22+.
- [Try a saved fix locally](https://blasto.dev/docs/web.md) with `serve --live-hotfix`. This experiment needs a current source build, an interactive terminal, `--function`, `--reply` and `--hidden-tests`. Ordinary servers have no trial controls.
- [Build a local Worker](https://blasto.dev/docs/worker.md) with `target/release/blasto build examples/web.blasto --emit=worker --release -o target/hello-worker`. Use a new output directory.
- [Request a missing expression](https://blasto.dev/docs/generation.md) with `target/release/blasto generate examples/generation/quote.blasto --function quote --json`.
- [Check a saved fix](https://blasto.dev/docs/fix.md) with `target/release/blasto fix examples/cart.blasto --reply examples/repair/cart-reply.json`. With a local Ollama model, substitute `--model qwen2.5-coder:7b` for the reply option. Review the proposal first. Only `fix --apply` changes the file.
- [Connect AI and GitHub](https://blasto.dev/docs/connect.md) to save a model choice or open a draft. A hosted choice with `--configured` can incur charges before GitHub confirmation.
- For [hosted AI](https://blasto.dev/docs/fix.md) use `--remote openai`, `--remote anthropic` or `--remote gemini` with `--model MODEL_ID`. This sends selected code and examples to the provider and may incur charges. Local model options and saved replies are separate.
- Add `--hidden-tests examples/repair/cart.tests` to the cart check for one more test that stays local.

## Read a grocery list from a file

**Source preview after 0.4.0.** Yesterday you saved milk in a text file. Today you want to add bread. Build [pantry.blasto](https://github.com/blasto333/blasto/blob/main/examples/pantry.blasto) once. The program runs on its own after that.

Run these commands from the repository root on macOS or Linux. Start with a new `pantry` executable name.

```sh
cargo build --release --locked
target/release/blasto build examples/pantry.blasto --release -o pantry
printf '%s\n' '["Milk"]' | ./pantry Bread
```

```output
["Milk","Bread"]
```

The pipe `|` sends the list to `@stdin saved: str`. The program adds the item you typed and prints the new list. To read a real file, use `./pantry Bread < yesterday.json`.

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
- Avoid `>` for a file you want to keep. A shell can clear the old file before your program runs. See [input limits](https://blasto.dev/docs/syntax.md).

### Stop a save if the file is damaged

The [check-list program](https://github.com/blasto333/blasto/blob/main/examples/check-list.blasto) copies a list of names only if every item is readable. A missing closing bracket should give you a clear message. Try this with a fresh output name.

```sh
printf '%s' '[' | target/release/blasto run examples/check-list.blasto --save-as checked.json
```

```output
Check your list.
```

The command exits with an error. No `checked.json` is created. Change `'['` to `'[]'` and run it again. This time Blasto saves an empty list.

In `main`, end the block with `fail("Check your list.");` to print a fixed, single-line message to standard error and exit with status 1. `--save-as` discards any output from that run. Ordinary terminal output already printed stays visible. For a helper that can continue, see `if let` in the [syntax guide](https://blasto.dev/docs/syntax.md).

## Give a small model a writing guide

**Source preview after 0.4.0.** Copy the first command’s output into your coding assistant. Add one request, such as “Write a Blasto program that prints a name twice, once on each line.” The command works offline, even outside a project. It does not call a model.

```sh
target/release/blasto doc --agent
target/release/blasto doc --agent --json
```

The second command returns `blasto.agent.v1` with the same text in `guide`. The website serves [the short guide](https://blasto.dev/llms-short.txt), [an index](https://blasto.dev/llms.txt) and [the full reference](https://blasto.dev/llms-full.txt). Use the local guide to match your compiler version.

For a small program with labels, two lines, a choice or a helper, try [four examples](https://blasto.dev/llms-examples.txt). Get the same guide offline with `target/release/blasto doc --agent=examples`. It asks the model to write only the program. Give it your own tests afterward. [Compare two sets of results](https://github.com/blasto333/blasto/blob/main/benchmarks/open-model/REPEAT.md).

If an agent swaps two inputs, give it the first line too. For a podcast, try `fn main(seconds: u32, show: str) {` and ask for the whole file. [We tried this with two models](https://github.com/blasto333/blasto/blob/main/benchmarks/open-model/INPUTS.md). Both used the right types more often. Check the output as well.

To ask what a program prints, give the model the input names and values, such as `name = "Jo"`. Have it predict each line. For trusted code, run the program to check its answer. [See what changed when we named the inputs](https://github.com/blasto333/blasto/blob/main/benchmarks/open-model/CARDS.md).

In a [second set of exercises](https://github.com/blasto333/blasto/blob/main/benchmarks/open-model/FOCUS.md), Qwen got 19 of 32 predictions right with the reading guide and named inputs. Four examples helped it write 22 of 32 programs correctly. One compiler pass fixed one more. Check what the code does, especially when you asked for a helper.

In a [six-model comparison](https://github.com/blasto333/blasto/tree/main/benchmarks/open-model/compact), four examples saved 84% of the input tokens for writing. Both guides produced six working programs in 48 attempts. The two guides solved different problems. Keep a test for an empty input or a count of zero. The [benchmark guide](https://github.com/blasto333/blasto/blob/main/benchmarks/open-model/compact/ACTIONS.md) explains how to measure your model's accuracy and speed.

## Pick a guide for a specific task

**Source preview after 0.4.0.** If you want a program that cleans up names, give your coding assistant the [text guide](https://blasto.dev/llms-text.txt) and one request. Try “Take a name, remove spaces at both ends and print it in uppercase.” The first command below gives you the guide offline.

```sh
target/release/blasto doc --agent=text
target/release/blasto doc --agent=read
```

When you need an exact word, put it in quotes. Try “Take a count. Print `"full"` for eight or more seats and `"open"` for fewer.” Check seven and eight. See [what the model got right and wrong](https://github.com/blasto333/blasto/blob/main/benchmarks/open-model/LABELS.md).

[Try a ferry sign](https://github.com/blasto333/blasto/blob/main/benchmarks/open-model/COMPOSE.md). Given `"  Sandy Bay "` and `"9 AM"`, the program should print `SANDY BAY at 9 AM`. A text guide helped the model put the pieces on one line. For two lines, [use two print calls](https://blasto.dev/docs/#missing-semicolon).

Want `Seat 7`? Ask for `"Seat "` followed by the seat number. Put the space inside the quotes. In [16 short requests](https://github.com/blasto333/blasto/blob/main/benchmarks/open-model/SPACING.md), that helped a small model keep the spaces in its answers. Check punctuation too. One program printed five dashes where we asked for three.

The current text guide uses [several pieces in one print](https://blasto.dev/docs/#print-a-label-and-a-number). Earlier compilers accept only one. Use the guide that comes with your compiler.

Use the second command for the [reading guide](https://blasto.dev/llms-read.txt). Paste the guide, then your program. After the code, write each input on its own line, such as `name = "Jo"` and `count = 2`. End with `Output:`. The model predicts what will print. Check its answer by running trusted code.

Each command prints instructions. It never reads your project, runs code or contacts a model. Add `--json` for the same `blasto.agent.v1` format. Choose one guide at a time. Keep private code and inputs out of prompts sent to external services.

Start with the plain model. In [a small experiment](https://github.com/blasto333/blasto/blob/main/benchmarks/open-model/EXPERIMENTS.md#text-adapter), an optional add-on called LoRA helped a model write text programs but made it worse at predicting what code prints. The guides work without any extra training.

[Two small models](https://github.com/blasto333/blasto/blob/main/benchmarks/open-model/SMOL.md) did better with the short guides. Still, try an input that could expose a mistake. We asked for a lowercase file name. One program ran and turned `Soup` into `Soup.txt`. It should have printed `soup.txt`.

## Ask what a program prints

**Source preview after 0.4.0.** Will a group of four get in when only three seats are left? Prepare the question for your coding assistant, then check the answer by running the [ticket desk](https://github.com/blasto333/blasto/blob/main/examples/gate.blasto).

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

Pass the values in order after `--`. Blasto checks the number of arguments, integer ranges and booleans, writes text as quoted JSON and normalizes numbers. This command does not accept `@stdin`. In [one trial](https://github.com/blasto333/blasto/blob/main/benchmarks/open-model/PAIRED.md) the model got 15 of 32 programs right using these messages. On [32 more programs](https://github.com/blasto333/blasto/blob/main/benchmarks/open-model/MIXED.md) it got 17 right. It sometimes combined two lines or changed the capitalization. Check predictions by running trusted code.

## Preview a compiler suggestion

**Source preview after 0.4.0.** Suppose a coding assistant writes `count += 1;`. Blasto can suggest `count = count + 1;` without asking the model again. Save `fn main() { let mut count = 3; count += 1; print(count) }` as `guests.blasto`.

```sh
target/release/blasto check guests.blasto --json --suggest
```

The original file still has an error, so the command exits with status 1. Look for this part of the reply.

```json
{"edits":[{"start":37,"end":39,"replace":"= count +"}]}
```

Review the change on a copy. Run the trusted copy and check that it prints `4`. Blasto checks the types in the proposed copy. It does not run the program, change your file, call a model or change a test.

For a tool, `start` is the first byte to replace and `end` is the first byte to keep. Count UTF-8 bytes from zero in the original file. Check the file has not changed. Apply the whole list to a copy from last to first, then review and test it. The replacements can contain local names. Keep them private.

Blasto can suggest up to eight changes in function bodies. It recognizes simple `+=` and `-=` statements and some calls written as methods, such as `name.trim()`, `name.lower()`, `name.upper()` and `items.len()`. The suggested `text.lower(name)` and `text.upper(name)` calls change ASCII letters only. It can also suggest `text.join(["Gate ", code])` for `"Gate " + code` or `text.contains(note, "rain")` for `note.contains("rain")`. Joining requires a quoted string and simple parts on one line. Arithmetic keeps its meaning. For `contains`, `starts_with`, `ends_with` and `replace` the receiver must be a name and the arguments must be names or quoted strings. A declared helper keeps its meaning. If the complete copy fails to type-check or the mistake is unsupported, the reply omits `edits`. A valid file still returns `{"ok":true}`.

The compiler can suggest a missing semicolon between two `print` calls on separate lines in one block. It can also finish an ordinary `let` when the next line starts with another `let` or, in `main`, a `print`. It keeps comments and indentation.

When you [choose one of three values](https://blasto.dev/docs/#choose-one-of-three-values), `--suggest` can wrap the second `if` and its final `else` in braces. It leaves `else if` statements unchanged. The whole value must fit on one line and stand alone, as in a `let`, a `print` argument or a helper's final result. Blasto skips longer chains, missing branches, comments inside the value and values that need another edit. It also skips a choice used as part of a calculation or followed by an index.

If your coding assistant uses a method from another language, Blasto can suggest a library call.

- For `name.strip()`, use `text.trim(name)`.
- For `name.to_ascii_uppercase()`, use `text.upper(name)`.
- For `name.to_ascii_lowercase()`, use `text.lower(name)`.
- For `name.startsWith("A")` or `name.startswith("A")`, use `text.starts_with(name, "A")`.
- For `name.endsWith("s")` or `name.endswith("s")`, use `text.ends_with(name, "s")`.
- For `name.includes("Jo")`, use `text.contains(name, "Jo")`.

These are suggestions for simple calls. Read the result and check any edge cases. For example, `text.upper` changes only ASCII letters.

When a model ends a helper with `return total;`, the compiler can suggest just `total`. See [how to finish a helper](https://blasto.dev/docs/#finish-a-helper). This suggestion only applies to a final name in a plain helper.

If a model writes `word.chars().count()`, Blasto can suggest `text.chars(word)`. For `word.bytes().count()` it suggests `text.bytes(word)`. Try [counting the letters and bytes in Café](https://blasto.dev/docs/#text-functions). A model might also write `word.repeat(3)`. The preview suggests `text.repeat(word, 3)` for a plain count written in digits. With `"Hi"` this gives `"HiHiHi"`. The [result limit](https://blasto.dev/docs/#other-small-functions) is 1 MiB per call.

For example, a model may write `name.replace('_', ' ')`. Blasto uses double quotes for text. The compiler can suggest `text.replace(name, "_", " ")` for two simple single-quoted characters. Run the corrected copy with `Blue_Sky` and check for `Blue Sky`. This suggestion covers printable ASCII characters without backslashes or quotes.

### Save a suggested fix

**Source preview after 0.4.0.** Try this with the [guest count example](https://blasto.dev/docs/#preview-a-compiler-suggestion) saved as `guests.blasto`. Choose a new `.blasto` filename in an existing folder you control. The file system must support hard links.

```sh
target/release/blasto check guests.blasto --json --suggest --save-as fixed.blasto
```

The command exits with status 1 because `guests.blasto` still has the mistake. Look for `"saved_copy":"fixed.blasto"` in the JSON. This means the compiler checked the corrected copy and saved it. It never replaces a file or runs your program. An already valid program or a mistake without a checked suggestion creates no file.

Open `fixed.blasto`. You should see `count = count + 1;` and the original `print(count)`. After reviewing this example, run `target/release/blasto run fixed.blasto` and look for `4`. For your own program, check your tests before accepting the change.

If the save fails, the JSON reports the reason and keeps the first error in `original`. If the source changed during the check, review the latest file and check it again.

## Look up library functions

**Source preview after 0.4.0.** Want to replace a word? The first command shows how to call `text.replace`. The second gives a coding agent the same information as JSON.

```sh
target/release/blasto doc --builtins
target/release/blasto doc --builtins --json
```

The [online catalog](https://blasto.dev/docs/builtins.json) lists 24 functions. Use the local command to see exactly what your build supports. It works offline without a project, source file or AI model.

For agents, check `ok` and the schema `blasto.builtins.v1`. Look up a `name` in `functions` and read `inputs`, `result`, `description` and `example`. The examples for `json.decode` and `text.split` include the required list declaration. `[T]` means a list whose items share a type. `value` stands for any input supported by `json.encode`.

## Check a change before sharing it

**Source experiments after 0.4.0.** Build the latest checkout as shown above. Check `target/release/blasto --help` for `--affected`. These commands work locally without an AI model.

- List the functions in a PHP file with `target/release/blasto import php examples/migration/tickets.php --list`. [Select just one](https://blasto.dev/docs/migration.md) with `--function admission`.
- Render the [homepage](https://github.com/blasto333/blasto/blob/main/website/home.blasto) with `target/release/blasto website/home.blasto`. See [the syntax guide](https://blasto.dev/docs/syntax.md) for HTML, JSON and string functions. Use `target/release/blasto --licenses` to see the compiler and dependency notices.
- To [find a function across files](https://blasto.dev/docs/#find-a-function-in-a-project), run `target/release/blasto map examples/shopping --find grocery --json`. Add `--source` for its code or `--notes` for its project rules.
- Before editing, [find callers, web routes and tests](https://blasto.dev/docs/documentation.md) with `target/release/blasto doc examples/tickets.blasto --affected seats`. This lists possible uses without running them.
- [Check examples in comments](https://blasto.dev/docs/example-tests.md) with `target/release/blasto test tickets.blasto --doc` after saving the linked example. Run ordinary tests separately.
- [Find a small counterexample](https://blasto.dev/docs/explore.md) with `blasto explore`. Supply `--against` to find where two answers differ. This runs trusted tests locally on two targets and leaves expected answers to you.
- [Keep the example as a test](https://blasto.dev/docs/#keep-the-example-as-a-test) with `explore` by adding `--expect 'seats(0, 1) == 1' --save-as adult.tests` to the comparison. A difference still exits with code 1. Run `target/release/blasto test first.blasto --extra-tests adult.tests` to check your answer alongside the original tests.
- [Compare two files](https://blasto.dev/docs/change-review.md) with `target/release/blasto diff before.blasto after.blasto --only-body seats`. The check fails unless the only edit replaces the final expression of the `!pure` helper `seats`. Run the tests to check the answer.
- [Describe a web API](https://blasto.dev/docs/documentation.md) with `target/release/blasto doc examples/web.blasto --openapi`. It prints OpenAPI 3.1 JSON without starting a server.
- [Check Worker build tools](https://blasto.dev/docs/worker.md) with `target/release/blasto doctor --target=cloudflare-workers examples/web.blasto`. This checks routes and the Rust WebAssembly target without deploying anything.

## See which helpers ran

**Blasto 0.4.0.** Build from the repository root. Look for `--coverage` in `target/release/blasto --help`.

```sh
cargo build --release --locked
target/release/blasto test examples/tickets.blasto --coverage
```

```output
2 passed, 0 failed
Coverage: 1 of 1 helpers called
```

Both tests called `seats`. Both groups had staff. You could still [try a group without staff](https://blasto.dev/docs/fix.md). A helper counts as covered after one call, even if a different input would take a different path.

Add `--json` to see how many times each helper ran.

```json
{"schema":1,"ok":true,"tests":2,"failures":[],"coverage":{"covered":1,"total":1,"calls":{"seats":2},"uncovered":[]}}
```

The counts include calls through other helpers and calls on either side of a test. Tests skip `main`. A missed helper appears in `uncovered` and does not fail the run. A wrong answer still fails. With no tests, the command returns `no_tests`. Use `--target wasm32-wasip1` to count calls in WebAssembly. Ordinary builds and tests without `--coverage` have no counters.

## What needs to be installed?

- Install Rust 1.88+, Cargo and a native linker, or use the [offline Linux x64 SDK](https://blasto.dev/docs/sdk.md). A standard server build downloads missing HTTP libraries on first use.
- Use Node.js 22+ for the npm launcher, WASI tests, replay, generation, fixes and test suggestions. For WebAssembly builds and repair verification, install the target with `rustup target add wasm32-wasip1`. The SDK bundles the target.
- The [Linux SDK isolation option](https://blasto.dev/docs/sdk.md) runs `test`, `fix --reply` or `generate --reply` in a local Docker container. In the latest SDK after 0.4.0, `replay` can also run there. The container uses the pinned Node.js image and needs no host Node installation.
- A native executable runs on a matching OS and processor with compatible system libraries. It needs no Blasto or Rust installation.

## What does --release do?

`blasto run main.blasto` is useful for quick edits. Add `--release` to optimize the program and strip debug data. Compilation takes longer. Both modes check integer overflow.

To time a program, build once and run the saved executable repeatedly. On Linux or macOS, try the [quick start](https://blasto.dev/docs/quickstart.md) file. Windows adds `.exe`.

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
- Building for another platform requires its Rust target and sometimes a linker. Run the WebAssembly file in a WASI Preview 1 runtime. The preview's `--emit=server` builds only for the current machine.

### Run the cart from assembly

Three $5 mugs cost $15. You can see the instructions that calculate the total, then check that a program built from those instructions gives the same answer.

In a source checkout after 0.4.0, build the [cart](https://github.com/blasto333/blasto/blob/main/examples/migration/cart.blasto) on x86-64 Linux. Run each command from the repository root.

```sh
target/release/blasto build examples/migration/cart.blasto --release -o target/cart
./target/cart 5 3
target/release/blasto build examples/migration/cart.blasto --release --emit=asm -o target/cart.s
```

The program prints `15`. Open `target/cart.s` in a text editor. On our x86-64 build, the line with `imull` multiplies the price by the quantity. Other processors and compiler versions can use different instructions.

A `.s` file is text. An assembler turns it into machine code. A linker adds the libraries and startup code the program needs. A normal `blasto build` handles this for you.

To check those steps separately, use the source compiler with Rust 1.88.0, Python 3.9+, `cc`, `ar`, Node.js 22+ and the `wasm32-wasip1` target. Run the [assembly check](https://github.com/blasto333/blasto/blob/main/tests/assembly.py).

```sh
python3 tests/assembly.py --blasto target/release/blasto
```

The check makes new listings in a temporary folder. It assembles and links them, then compares the output, errors and exit codes with normal native and WebAssembly builds. It covers 100 orders, 9 invalid commands and 2 discounts. Only the WebAssembly check needs Node.js.

### Build a CGI program

**Latest source after 0.4.0 only.** Look for `cgi` under `build` in `target/release/blasto --help`. From the repository root, compile the ticket price route for a shared host that allows native CGI.

```sh
target/release/blasto build examples/browser/server/quote.blasto --emit=cgi --release -o target/tickets.cgi
```

The build saves one executable for the current machine. Omit `--target`. Keep the `.blasto` extension on the source file. Without `-o`, this command writes `target/blasto/release/quote.cgi`. Your web host starts the program for each request. Check the [CGI walkthrough](https://github.com/blasto333/blasto/tree/main/examples/browser/cgi) for system requirements, file permissions and a test request.

## Call Blasto from JavaScript

**Latest source after 0.4.0 only.** Four guests fit in one row. For five guests, the page shows **Two rows**. JavaScript displays the answer. A [Blasto function](https://github.com/blasto333/blasto/blob/main/examples/browser/client/rows.blasto) works it out in your browser without sending the guest count to a server. Try groups of one to eight.

From the [repository](https://github.com/blasto333/blasto) root, build the development compiler and install the WebAssembly target. Look for `browser` under `build` in the help. Start with a new `public` folder for this example.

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

Try the [shopping list](https://github.com/blasto333/blasto/tree/main/examples/shopping) in the latest source. A Blasto template builds the page. The browser calls `shop.item(name, bought)`. The Blasto function uses a [helper that returns a record](https://github.com/blasto333/blasto/blob/main/examples/shopping/list.blasto), then passes it to `json.encode`. JavaScript reads the JSON and saves the item locally.

### Choose a browser function

- Put browser code in its own `.blasto` file. Keep `main` for command-line use or leave it empty. The compiler checks it and the browser skips it. Choose one helper marked `!pure` with `--function`. The name `then` is reserved for JavaScript promises.
- Keep all `@GET` routes in a separate [server file](https://blasto.dev/docs/worker.md). Treat browser files and results as public. Keep secrets, permission checks and final decisions on the server. See the [browser example](https://github.com/blasto333/blasto/tree/main/examples/browser).
- `await Blasto.load()` looks for `program.wasm` beside `blasto.mjs`. You can pass a same-origin URL string or `URL` object. In Node.js, pass a precompiled `WebAssembly.Module`. Load only reviewed files from fixed locations. Never let a visitor choose the program or its URL.
- Call `shop.seating(5)` without `await`. Each call runs synchronously in a fresh WebAssembly instance. Long calculations can block the page. Failed loads reject the promise and failed calls throw an error.
- `seating` is a method on the JavaScript object. The generated module passes WASI arguments to the compiled program and reads its printed result. The Wasm file has no direct `seating` export.

### Pass values between JavaScript and Blasto

Supply up to 32 arguments in declaration order. Use the same types for results. Keep whole records inside Blasto.

- For `u8`, `u16`, `u32`, `i8`, `i16` and `i32`, use JavaScript numbers that are whole and within the declared range.
- For `u64` and `i64`, use JavaScript `BigInt` values such as `5n`.
- For `bool`, use `true` or `false`. For `str`, use a string. Each string argument can contain up to 4,096 UTF-8 bytes. NUL characters and unpaired UTF-16 surrogates are rejected.
- Output is limited to 1 MiB per call. These limits do not make untrusted programs safe to run.

## Read diagnostics

Save `fn main() { print(?) }` as `bad.blasto`. The compiler needs a value to print. Running `blasto check bad.blasto --json` exits with status 1.

```json
{"ok":false,"code":"parse","file":"bad.blasto","line":1,"column":19,"message":"unresolved expression hole"}
```

Replace `?` with `"Hello"` and check again.

**Source experiment after 0.4.0.** For [common mistakes](https://blasto.dev/docs/error-help.md) such as a missing `fn main` or semicolon, Blasto adds a short hint and a documentation link. The compiler picks the hint locally. In JSON, `hint` and `docs` are optional. A hint never runs a command or edits a file.

For agents, read one JSON object from stdout and check the exit status. Handle `parse` or `compile` by inspecting the source. For `usage` check flags, for `io` check paths, and for `toolchain` check installed tools. Location fields may be missing or null. Use `code` for decisions. Treat `message` as a hint. Run `blasto --help` for the installed command list.
