# Blasto · An AI-native language built for speed

**Build with AI. Run fast.** Ask for help with a bug and [watch a fix in 24 seconds](https://blasto.dev/#film). Your app can run on its own, even offline.

Blasto is a **general-purpose programming language**. Our goal is to let you build any kind of software and run it in any environment. That could be a command-line tool on your laptop, a website running in Docker, a phone app or the embedded software inside a tiny sensor. [See what runs today and what’s planned.](#one-codebase-optimized-for-each-target)

We want the [language to stay small](PLAN.md#keep-the-language-small). One clear way to do a job makes code easier to learn and easier for AI to check. A first program should fit in one file. Larger projects can add structure when they need it.

Familiar syntax should help AI make fewer mistakes. We [test that idea](benchmarks/open-model/plain/) by writing the same programs two ways and checking them against the same answers. We want changes that help across different models and still keep existing programs working.

Imagine a cashier searching for a blue mug while the store’s internet connection is down. With the catalog on the laptop, the cashier should still see the right products and prices as they type. The store search is a goal for Blasto. The compiler and smaller examples are available today.

## What you can try today

- **Cargo, npm, Homebrew and Docker · 0.4.0.** [Install Blasto](README.md#install-with-cargo). Save a program as `main.blasto` and run `blasto main.blasto`.
- **Windows x64 · 0.4.0.** [Get the signed Windows download or check WinGet](README.md#get-blasto) or [build from source](README.md#install-from-source) to try [an interactive guest list](https://blasto.dev/#examples), [a local web server](docs/language/web.md), [a PHP import](docs/language/migration.md) or [a tested AI suggestion](README.md#test-and-replay-a-saved-repair).
- **Test coverage in 0.4.0.** [See which functions your tests called](README.md#find-a-missing-test). Ask AI for other inputs if you want ideas. You decide what the answers should be.

**After 0.4.0, in the development checkout.** You can [add up a lunch order](examples/order.blasto) using a list and a loop. Or [count the items you can afford](examples/affordable.blasto) with `for price in prices` and a simple `if`. When two fixes pass the same test, [ask Blasto where they disagree](docs/EXPLORE.md). You choose the right answer and [keep that example as a test](docs/EXPLORE.md#keep-the-example-as-a-test).

Our top priority is helping small, open models **read and write Blasto**. Can a model tell you what a program prints? Can it write a program that works on the first try? We [check both skills on new programs](benchmarks/open-model/REPEAT.md) and count how often a [compiler suggestion](docs/language/cli.md#preview-a-compiler-suggestion) helps.

A larger model can help [write practice programs](benchmarks/open-model/training-v2/). Blasto tests them on two builds and saves the ones that pass for review. The small model gets its own exam with new problems.

Try [four short examples](https://blasto.dev/llms-examples.txt) for writing and [input names beside their values](docs/language/cli.md#ask-what-a-program-prints) for reading. Both [Qwen and SmolLM2](benchmarks/open-model/SMOL.md) benefited from shorter guides on an earlier test. A small model add-on called LoRA helped with [some text programs](benchmarks/open-model/COMPOSE.md) and hurt other tasks. With the same short instructions, a [reading adapter](benchmarks/open-model/REPEAT.md) got three more answers right on each of two sets. A longer guide beat it on one set. We keep LoRA optional.

A smaller prompt can save money and still miss important cases. In a [six-model trial](benchmarks/open-model/compact/), four examples used 84% fewer input tokens for writing. Both guides produced six working programs in 48 attempts, but they solved different problems. Track what improves and what breaks.

**Keep the rules simple.** Use `let` for local values. [Add a type](docs/language/syntax.md#give-a-local-value-a-type) when it matters. If a coding assistant writes `name.strip()`, the development compiler can [save a checked copy](docs/language/cli.md#save-a-suggested-fix) using `text.trim(name)`. You can review it before you run it.

We want everyday programs to be easy to write. [Check amounts from a file](examples/expenses.blasto), [count guests](examples/guests.blasto), [number seats](examples/seat-numbers.blasto), [pass a list to a function](examples/prices.blasto) or look up [24 library functions](https://blasto.dev/docs/builtins.json). Rust supplies the underlying tools. You write Blasto. We [check old programs](verification/syntax/) on every compiler change so common forms stay familiar.

The development checkout also lets you [keep an item’s name and price together](examples/products.blasto) in a record. You can [pass the whole item to a function](examples/tea.blasto), add up a list of prices or turn the items into JSON for another app. A function that just checks the price can [avoid copying a long name](benchmarks/README.md#does-passing-a-whole-product-cost-more).

A model often tries to put a label and a number in the same `print`. The development build now accepts [`print("Stop ", 7)`](docs/language/syntax.md#print-a-label-and-a-number). [See how the model did](benchmarks/open-model/PRINT.md) when we taught it this form. Even [showing the exact space](benchmarks/open-model/SPACING.md) helped it write more working programs.

A list can now [start empty and grow](examples/groceries.blasto) in the source preview. It can also [reopen a list from JSON](examples/reload.blasto) and [save a new copy of a file you choose](docs/language/cli.md#read-a-grocery-list-from-a-file). The program can [notice a damaged file](examples/first-item.blasto) and stop before saving. A command can also [point to the bad item](docs/language/cli.md#find-the-bad-item) without printing your shopping list. A [menu](examples/menu.blasto) can use the same `if let` check to tell you when an item is missing. Two cartons of milk can have different check marks. If you try to [remove an item that’s already gone](examples/remove-item.blasto), the program can explain what happened and keep going.

Try the [shopping list](examples/shopping/). Blasto runs in the browser and makes each item. JavaScript saves the list so you can close the page and pick up where you left off. A Blasto program that manages its own storage is still a goal.

As a program grows, give related functions a shared name. In the latest checkout, [`cart.total` and `invoice.total`](examples/totals.blasto) keep the price of the books separate from the price with delivery. A small program can still use a plain `total`.

## What happens when AI gets it wrong?

Three items at $5 each should cost $15. The [cart example](examples/cart.blasto) returns $8 because it adds the price and quantity. The test describes the expected answer.

In 0.4.0, `blasto fix` runs the tests and can ask a local model for a change. You can also [choose OpenAI, Anthropic or Gemini](docs/language/fix.md#use-a-hosted-model) directly. You decide when code leaves your computer and when to spend money on an API call. You can also try the saved answer offline. It replaces addition with multiplication. Blasto tests the change both on your computer and in WebAssembly. You review the result and decide whether to save it.

One rule can cover many examples. In the source preview after 0.4.0, [check that an empty cart costs $0](examples/empty-cart.blasto) at every whole-dollar price from $0 through $15. Blasto checks those prices before it offers a fix. A price outside that range still needs a check. [Compare Blasto’s tests with Rattle’s proofs.](README.md#blasto-vs-rattle)

**We want a [fully verified Blasto compiler in Rattle](verification/rattle/COMPILER.md).** If you write a program that prints `6`, we want a proof that the compiled program prints `6` under the same conditions. Start with a small language on Linux and prove each additional feature and target separately.

We want developers to see exactly what each check guarantees. Our [cart experiment](verification/rattle/) uses Rattle to compare the math in Blasto with the math in the Rust it generates. In that model, zero items cost nothing and one item costs its price. Both totals fit whenever the price fits. We also prove a rule for finding the highest price that keeps the total in range. For 32-bit inputs, checking that price gives the same answer as checking the final total in the model. On Linux and WebAssembly we compare the compiled cart with a direct build of that Rust code. We also try real inputs to check what happens when a total gets too large.

The Linux SDK preview can [show what went wrong inside Docker](docs/language/sdk.md#reproduce-the-bug-before-asking-for-a-fix). You can inspect the failure before sharing it with anyone. When you’re ready, [ask a local model for one suggestion](docs/language/repair.md#ask-for-a-suggestion-between-two-checks). A fresh container checks the answer without external network access.

Tests can miss mistakes. A model might return `15` for every cart. A test for an empty cart catches that shortcut. The preview can also check [a fourth cart](examples/repair/cart.tests) without telling the model about it. In the source preview, [50 small bugs](benchmarks/README.md#check-50-repairs-offline) let us check how often extra tests catch a shortcut. We still need to measure how well real models fix them.

Every pull request runs five Blasto examples on native code and WebAssembly. If a calculation Blasto can repair fails on `main`, the report links to the [owner’s repair action](docs/GITHUB_ACTIONS.md#from-ci-to-a-reviewed-fix). When the owner requests a fix, the model can propose a calculation. The original tests stay in place. When the owner chooses **Try a fix**, a verified correction to a real failure goes to a draft pull request by default. Blasto double-checks the fix without calling the model again. The original failure stays visible. [Try a saved fix on a local server](docs/language/web.md#try-a-fix-on-your-computer) with a separate opt-in. You choose when to test it with a few requests, use it for every request to that route or switch back. The experiment is limited to your computer. Changes to payments, login and permissions need human approval.

What if a test in Chrome finds the mistake first? In the latest development checkout you can [turn a wrong seat count into a test](examples/browser-repair/) and check a fix on a copy. You can also [collect a server alert](examples/alerts/) without saving anyone’s request. [Connect a model and GitHub](docs/language/connect.md) to turn a crash you can repeat into a draft change. You choose the repository, tests and budget. You review the result before it ships. An alert tells you where to look. A test tells Blasto what the right answer should be.

## Give AI just the code it needs

If the problem is a grocery name, an assistant should be able to find the function that cleans up the name without loading the whole web page. The [local project map](docs/language/documentation.md#find-a-function-in-a-project) in the development checkout after 0.4.0 can find a function or record across files. An assistant with file access can read [a saved map](examples/shopping/blasto-map.json). Ask for the code or your own project notes separately. We want to measure how much this saves while checking that the answers stay accurate.

## How a fix can help the next developer

Before you change the cart total, [find out what uses it](docs/language/documentation.md). The latest source shows which functions, web addresses and tests might be affected. This check works offline.

When the owner explains that the guide needs a seat, keep that answer in a test and in the example people read. If a rule is unclear, show a small case where two possible fixes disagree. The [design notebook](BRAINSTORM.md) explains these ideas and how to keep private data out of repairs.

## How Blasto helps AI write faster code

Suppose the cashier sees ten results, but the app sorts every matching product first. Could it keep only the ten best matches while it searches?

We want a coding assistant to try that change and [measure it on the store laptop](PLAN.md#the-performance-demonstration). It must return the same products in the same order, even when two products tie. The cashier should see the results sooner. Both conditions matter.

## Keep performance measurable

Compare the same task on the same machine. Measure how long it takes and how much memory it uses. One goal is to run selected programs within 10% of the time taken by equivalent optimized Rust. This is a target. See the [benchmark guide](benchmarks/) for what we can measure today.

## One codebase, optimized for each target

Imagine writing the price calculation for a shop once. Use it at the checkout counter, on the website and in a phone app. Each device gets its own build and its own controls. The same tests check the price everywhere.

**What you can run today**

- **Command line (CLI).** Build a native program on Linux, macOS or Windows. You can also run a WebAssembly command with WASI. On x86-64 Linux, [assemble the cart yourself](docs/language/cli.md#run-the-cart-from-assembly).
- **Docker.** [Package your app](examples/docker/) for Linux on Intel or AMD (x64) and Arm (64-bit).
- **Web.** [Start a local server](docs/language/web.md), [try the cart in your browser](https://blasto.dev/#examples) or [see Blasto run on Cloudflare](https://blasto.dev/cloudflare/).

In the source preview after 0.4.0, [one cart calculation imported from PHP](examples/migration/) runs on the command line, in a browser, on a native server and in a [local Cloudflare Worker](docs/language/worker.md). You can also [call Blasto from JavaScript](examples/browser/), [use CGI on a shared host](examples/browser/cgi/) or [put a server behind Apache or Nginx](examples/browser/proxy/).

**Where we want to go next**

- **Desktop and mobile apps.** Share the same logic with a Windows, Mac, Linux, iPhone or Android app. Each app should use the buttons and menus people expect on that device.
- **Embedded devices.** A tiny sensor should be able to turn on a warning light even without an operating system. We still need to build and [test this on a real device](PLAN.md#processor-coverage).

## How Docker picks the right binary

Docker selects the [Blasto image](README.md#run-with-docker) for your processor. One command works on both Intel and Apple Silicon Macs using Linux containers. The [Docker example](examples/docker/) shows how to package your own program.

## One request, several operating systems

We want the same code to download a catalog on a phone or a server. Each system could use its own network tools. A developer should be able to set a time limit, cancel a slow download and handle a missing file the same way everywhere.

## Pick how the work runs

A small shop might process one file at a time. A larger shop could request several supplier catalogs at once or split a large calculation across processor cores. We want developers to choose what fits the job and limit how much work can run at once.

## Mix languages before rewriting them

Keep a working checkout system. Move one calculation into Blasto, compare the answers and switch only when the results agree. On [blasto.dev](https://blasto.dev/), three public examples run in a separate browser worker. They can read the inputs and print answers. They get no access to files or the network.

## What can realistically be converted?

Blasto 0.4.0 [imports a small PHP function](docs/language/migration.md) with integer inputs and an integer result. The [comparison](examples/migration/) checks 606 prices. In the source preview you can [check the fix against PHP in a browser](docs/language/migration.md#check-the-repaired-cart-in-a-browser) and [keep the last working cart open while you edit](docs/language/migration.md#keep-the-cart-open-while-you-edit). An entire application also depends on databases, libraries and user sessions. The development build lists functions in a PHP file and explains which ones are blocked. Choosing one calculation brings along the helpers it needs. A familiar operation such as `json_encode` becomes [`json.encode`](docs/language/syntax.md#built-in-functions) for supported values.

## Can Blasto build a real website?

Our [homepage](website/home.blasto) is the first example. A Blasto function creates each section. The build combines the sections and checks that native code and WebAssembly produce the same page. [Cloudflare serves the finished HTML](docs/CLOUDFLARE.md). The [live greeting](https://blasto.dev/cloudflare/) runs on Cloudflare when you click a button. The [cart](https://blasto.dev/#examples) runs in your browser. We use CSS for layout and JavaScript to display the answers. In the development checkout, [HTML templates](docs/language/syntax.md#html-templates) let us write a section once and fill it with different names. Blasto checks the names and escapes the text.

## Ideas we're borrowing from other languages

We like Rust’s memory checks, Go’s built-in tools and Python’s simple examples. We want Blasto to explain errors in terms of the code you wrote and make it easy to test a change before accepting it.

## How we'll know whether this helps

Give several models the same 50 bugs. Compare replacing a whole function with changing one expression. Count every retry and check each answer against extra tests the model never saw. Our goal is to use 25% fewer tokens per successful fix while passing at least as many of those tests. See the [engineering plan](PLAN.md) for the experiments.
