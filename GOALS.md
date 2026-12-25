# Blasto · Change the code. Keep your rules.

**Software can run perfectly and still get your business wrong.** Imagine booking a bus for three paying guests and a guide who rides free. A program that reserves one seat per ticket leaves the guide behind.

We want to help you catch that missing rule while you’re building the app. Once you decide that everyone riding needs a seat, the project should remember it. A new developer, another AI or a rewrite should have the same test to run.

[Read the one-page PDF](https://blasto.dev/blasto-vision.pdf) · [See the vision on blasto.dev](https://blasto.dev/#projects) · [Follow daily progress](https://blasto.dev/updates/) · [Subscribe via RSS](https://blasto.dev/updates/feed.xml)

## How the three projects fit together

1. **Blasto AI can ask about a missing rule.** “Does the guide ride on the same bus?” If you say yes, the booking needs four seats. If the guide meets the group there, three could be right. The person who runs the tour knows which rule applies.
2. **Blasto Spec records the answer.** Save a plain-language rule with [examples a computer can check](spec/website/tour.blastospec). Three guests and one guide need four seats. Four guests need six seats if both guides ride. A group of two without a guide needs two.
3. **Blasto runs the code.** Use a familiar TypeScript-style language to build a fast app. It compiles through safe Rust to native code or WebAssembly and can run offline without a model or API key. [See the targets.](#one-codebase-optimized-for-each-target)

**Why keep the rule separately?** A year later, someone rewrites the app and counts paid tickets again. Their tests use only guests traveling alone. Everything passes. Run your saved examples and you see the problem immediately. The app booked three seats for four riders.

**Try it today.** [Switch groups on the website](https://blasto.dev/#projects). The [source preview](spec/README.md#check-tour-seats-with-the-cart-and-greeting) checks three examples on native and WebAssembly builds. In the [offline tour exercise](ai/README.md#the-ride-back), four guests have two guides. How many guides ride to the museum? How many ride back? [Pick which question comes first](ai/README.md#choose-which-ride-to-discuss-first) or put either decision off. The assistant uses handwritten suggestions. No model runs.

**Our goal is to help software recover without losing your decisions.** When a check fails, AI could propose a fix. Blasto can already [try a saved fix on a copy](docs/CHANGE_REVIEW.md). You decide what ships. Eventually a team should be able to [rebuild a feature or a whole app from its rules](PLAN.md#rebuild-and-test-from-spec) and independently check the result. A passing test covers the example you gave it.

### Blasto Vibe

**Bring your own AI. Build and manage your apps in one place.** [Blasto Vibe](https://blasto.dev/vibe/) is a private workspace available by invitation. [Our goal](PLAN.md#blasto-vibe) is to give you one dashboard to see what’s running, what changed and what’s ready to ship across all your projects.

Imagine opening a browser and picking up any app you’ve built, even a year after the last chat. If you’re vibe coding, describe a change and try it in a private preview. If you’re a developer, open the same project, edit the source, run the tests and review the pull request. Switch between the two whenever you like.

**Opinionated defaults, your choice of tools.** Start a new project and Blasto AI would help you spot a missing decision, Blasto Spec would turn your answer into a test, and Blasto would build the app. Already have a project? Keep your language, editor, AI assistant and deployment pipeline. Start with one rule you want to protect. That rule stays with the project even when you change models or bring in a developer.

**[Our Website Started in a Facebook Group.](https://blasto.dev/blog/the-last-table/)** At Alder & Ember, a fictional Wagyu steakhouse, a server helps the owners vibe code their first website. Imagine adding OpenTable reservations, matching the hours on Google Business Profile and building iPhone and Android apps in the same Blasto Vibe project. A year later, one edit to tomorrow’s menu changes the side dish on all three screens. [Try the first rules offline](docs/showcases/steakhouse.md#try-the-source-preview).

**Pick up where you left off.** Blasto Vibe would show the connections, dependencies and secret names for the task at hand. To build the restaurant’s mobile apps, it could suggest a build service, check for an existing connection and help you sign up with your approval. Keep a secret private to one app or explicitly share it from a group or your account. The AI would never need the value. [See the plan](PLAN.md#what-each-app-needs).

**Your workspace stays yours.** You’d control the workspace, who has access and what it costs. We plan to make setup quick and guided, and we’ll provide the software and updates. You won’t need a Blasto account.

Your apps can run wherever you choose. Keep your code and rules in your repositories, update Blasto Vibe independently and decide what goes live.

### Blasto OS (coming soon)

[Blasto OS](https://blasto.dev/os/) is a lightweight Linux desktop and command-line system in development. It uses Debian 13 (Trixie), the LXQt desktop and Btrfs snapshots for rollback. The team writes new system tools in Blasto. No release date is set. [Follow development on GitHub](https://github.com/blastoinc/os).

### How much of the app needs a spec?

Try the [seat counter experiment](ai/README.md#rebuild-and-test-a-seat-counter). A five-seat class has three seats left when two people arrive. A program that counts people in pairs can get that right and still be wrong when one person arrives. Writing down that each person takes one seat gives the builder a rule. An independent set of tests checks every count from zero to five.

You choose. Start with one rule, such as how many seats are left. Cover a whole feature by checking what happens when people arrive, cancel or come back. Our goal is to let you connect those features into a spec for the entire app. You can also stop at one rule and keep using it for years.

The [source preview](spec/) includes `blasto spec check` in the same executable as the compiler. You can keep the rules in your project and check results from programs written in any language. The checker works offline without installing another tool. It covers individual operations and short sequences of actions. Even a whole-app spec would only check what you put in it. Our goal is a report for the whole app that tells you what passed, what failed and what you haven’t checked yet. An unanswered question stays open until you decide. When someone new asks what the app does, [`blasto spec describe`](spec/README.md#describe-an-app-in-plain-words) explains the specs offline by default. Only `--ai` sends them to an AI. When they have one question, [`blasto spec ask`](spec/README.md#ask-a-question-about-the-specs) answers from the specs on this computer.

We started with [two parts of our own website](spec/website/). A browser should show $15 for three $5 items. A visitor should be able to ask the server for a greeting, but only the server gets to set the clock. In the source preview you can check either rule alone or [check both together](spec/README.md#check-both-website-rules-together). If you only measured the cart, the four greeting examples stay visible as skipped.

### The film in words

[Watch the 32-second film](https://blasto.dev/blasto.mp4). A light bulb appears to an instrumental beat. Start with an idea. Code by hand or vibe code. Blasto AI asks what you mean. Your answers become tests in Blasto Spec. Build a fast app in Blasto for native code or WebAssembly. Change it. Test it again. You decide what ships.

## Three projects, one class

“I teach pottery. I want to see how many seats are left as people arrive.” Start with one example a teacher can check. In a class of five, two arrivals should leave **three seats**.

| Project | What the [source previews](docs/handoffs/README.md) show |
| --- | --- |
| **Blasto** | Tap **Check in one** twice. The app shows **3 seats left**. Tap **Undo** to free a seat. |
| **Blasto Spec** | Check the teacher’s examples [step by step](ai/README.md#check-each-step). After Undo there should be four seats left. Another language can use the same examples. |
| **Blasto AI** | [Review one question offline](ai/README.md). Start with a fixed description and saved suggestions. Skip cases already covered or set aside. Draft examples from the teacher’s answers. |

**Five students have arrived. Zero seats remain.** A sixth visitor sees **Class full**. Should the app also invite that visitor to join a waiting list? The teacher decides. The current examples check counts. They cannot answer that question.

Our goal is to help you build a new app or improve one you already use. Start with a [report from the app](ai/README.md#inspect-an-existing-app). If a count is wrong, the assistant points it out first. When the examples pass, it can ask about a missing case. For the class and shop, it can [draft a specification](ai/README.md#draft-a-specification-from-decisions) from your answers. Compare the next version with the same rules. Keep [undecided questions](ai/QUESTIONS.md) open. [See the plan](PLAN.md#three-independent-projects).

## What you can try today

Three items at $5 each cost $15. Save this as `main.blasto`.

```blasto
function total(price: u32, quantity: u32): u32 {
    return price * quantity;
}

function main(price: u32, quantity: u32): void {
    console.log(total(price, quantity));
}
```

```output
15
```

[Install Blasto 0.7.0](README.md#get-blasto) and run `blasto run main.blasto -- 5 3` to see that total. Blasto 0.7.0 uses only TypeScript-style syntax. Programs written for 0.4.0 need to be rewritten.

Here `u32` means a whole number from 0 through 4,294,967,295. If the total is too big, Blasto stops with an error. When a [menu item is missing](examples/menu.blasto), you can choose the message to show. You never get a made-up price of zero.

- [Count guests](examples/guests.blasto) with `for (const name of names)` and `name.trim()`. [Add up lunch](examples/order.blasto) with a counted loop.
- [Describe a product](examples/tea.blasto) with an interface. [Edit a shopping list](examples/groceries.blasto), [check a saved list](examples/first-item.blasto) or [ask for a smaller list](examples/check-list.blasto). [Try the browser version](examples/shopping/).
- [Start a web server](docs/language/web.md), [import a PHP function](docs/language/migration.md) or [test a saved AI suggestion](docs/language/fix.md).

**In the source preview after 0.5.0**, [pick a snack within your budget](examples/pick-snack.blasto). The compiler asks what to do if nothing matches. A free snack and an empty shelf should give different answers.

## Help small models get the right answer

An assistant should find the right file, explain what happens and fix a mistake without breaking another feature. [Try each step separately](benchmarks/open-model/RECIPES.md) to see where it needs help.

A coding assistant should recognize familiar names, get a short [language guide](docs/language/) and ask the compiler for exact types. Keep [one grammar](verification/syntax/) for people and models. Use `const` for fixed names and `let` when a value changes. [Write a type](docs/language/syntax.md#give-a-local-value-a-type) when the compiler needs help.

In [PR #117](https://github.com/blastoinc/blasto/pull/117), familiar syntax and library calls took the models from 2 working programs to 11 in 192 attempts. That was an early experiment. In a [separate six-model study](benchmarks/open-model/typescript/), accepting `+` between two strings helped six more attempts compile. None of those six gave all the right answers. That’s why we check reading, writing and repairs separately and run the finished Blasto code on Linux and WebAssembly.

Can a model find a bug in a folder of files, predict what happens and fix just the broken function? [Test it with and without a project map](benchmarks/open-model/project-tasks/). Check the time and cost alongside the result.

Give models [practice with checked answers](benchmarks/open-model/training-v2/), from a single calculation to a cabin booking report. Keep exam questions out of training. Measure how many answers improve with [a compiler suggestion](docs/language/cli.md#preview-a-compiler-suggestion) or a short guide before adding model training.

Test a small function once and reuse it by name. In the source preview after 0.5.0, [clean up a guest list](examples/guest-names.blasto) with the same function that cleans up one name.

Make sure a new kind of order cannot be forgotten. In the source preview after 0.6.0, [list the choices once](docs/language/types.md#handle-every-case-with-an-enum) and Blasto points to every place that does not handle one of them. [Keep the customer and the items with the order](docs/language/types.md#put-records-and-lists-inside-each-other), so one saved file holds all of it.

Help developers catch mistakes where data enters an app. In the source preview after 0.5.0, [read one ticket](examples/read-ticket.blasto) and check that it has a seat number before showing the seat.

A cafe program should be able to ask another service for the weather or a ticket without writing a new HTTP client. In the source preview, the [web service modules](docs/language/sdks.md) do that through the same client on a native program and a Cloudflare Worker.

A café can already keep orders in Gmail. In the source preview, [Gmail](docs/language/gmail.md) lists today's messages and sends a reply. The same inbox jobs work with Outlook and Fastmail.

## What happens when AI gets it wrong?

Three items at $5 each should cost $15. The [cart example](examples/cart.blasto) returns $8 because it adds the price and quantity. The test describes the expected answer.

`blasto fix` runs the tests and can ask a local model for a change. You can also [choose OpenAI, Anthropic or Gemini](docs/language/fix.md#use-a-hosted-model) directly. You decide when code leaves your computer and when to spend money on an API call. You can also try the saved answer offline. It replaces addition with multiplication. Blasto tests the change both on your computer and in WebAssembly. You review the result and decide whether to save it.

One rule can cover many examples. [Check that an empty cart costs $0](examples/empty-cart.blasto) at every whole-dollar price from $0 through $15. Blasto checks those prices before it offers a fix. A price outside that range still needs a check.

**We want a [fully verified Blasto compiler in Rattle](verification/rattle/COMPILER.md).** If you write a program that prints `6`, we want a proof that the compiled program prints `6` under the same conditions. Start with a small language on Linux and prove each additional feature and target separately. Today we can [inspect one Linux build](verification/rattle/README.md#check-the-linux-instructions) to see how it catches a total that is too large.

We want developers to see exactly what each check guarantees. Our [cart experiment](verification/rattle/) uses Rattle to compare the math in Blasto with the math in the Rust it generates. In that model, zero items cost nothing and one item costs its price. Both totals fit whenever the price fits. We also prove a rule for finding the highest price that keeps the total in range. We proved that 64 bits can hold every product of two unsigned 32-bit numbers. In the model, checking the price first gives the same answer as checking that full total. On Linux and WebAssembly we compare the compiled cart with a direct build of that Rust code. We also try real inputs to check what happens when a total gets too large.

The Linux SDK preview can [show what went wrong inside Docker](docs/language/sdk.md#reproduce-the-bug-before-asking-for-a-fix). You can inspect the failure before sharing it with anyone. When you’re ready, [ask a local model for one suggestion](docs/language/repair.md#ask-for-a-suggestion-between-two-checks). A fresh container checks the answer without external network access.

Tests can miss mistakes. A model might return `15` for every cart. A test for an empty cart catches that shortcut. The preview can also check [a fourth cart](examples/repair/cart.tests) without telling the model about it. In this checkout, [50 small bugs](benchmarks/README.md#check-50-repairs-offline) let us check how often extra tests catch a shortcut. We still need to measure how well real models fix them.

Every pull request runs five Blasto examples on native code and WebAssembly. If a calculation Blasto can repair fails on `main`, the report links to the [owner’s repair action](docs/GITHUB_ACTIONS.md#from-ci-to-a-reviewed-fix). When the owner requests a fix, the model can propose a calculation. The original tests stay in place. When the owner chooses **Try a fix**, a verified correction to a real failure goes to a draft pull request by default. Blasto double-checks the fix without calling the model again. The original failure stays visible. [Try a saved fix on a local server](docs/language/web.md#try-a-fix-on-your-computer) with a separate opt-in. You choose when to test it with a few requests, use it for every request to that route or switch back. The experiment is limited to your computer. Changes to payments, login and permissions need human approval.

What if a test in Chrome finds the mistake first? In the latest development checkout you can [turn a wrong seat count into a test](examples/browser-repair/) and check a fix on a copy. You can also [collect a server alert](examples/alerts/) without saving anyone’s request. [Connect a model and GitHub](docs/language/connect.md) to turn a crash you can repeat into a draft change. You choose the repository, tests and budget. You review the result before it ships. An alert tells you where to look. A test tells Blasto what the right answer should be.

## Give AI just the code it needs

In the [market preview](examples/market/), one file describes a purchase and adds up its cost. Another uses it to sell apples. Ask the compiler where the calculation lives and which tests depend on it.

If the problem is a grocery name, an assistant should be able to find the function that cleans up the name without loading the whole web page. The [local project map](docs/language/documentation.md#find-a-function-in-a-project) can find a function or interface across files. An assistant with file access can read [a saved map](examples/shopping/blasto-map.json). Ask for the code or your own project notes separately. We want to measure how much this saves while checking that the answers stay accurate.

For a missing rule, an assistant may need no code at all. [Try the class and shop](ai/README.md#ask-a-question-without-sharing-the-app). A local check finds the right function before preparing a question. The owner still decides which rule to add.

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

The [pottery class preview](examples/check-in/) shows the goal for shared code. Write the seat count once and let the browser and server use it. Choose which calculations people can inspect on their device.

In this checkout, [one cart calculation imported from PHP](examples/migration/) runs on the command line, in a browser, on a native server and in a [local Cloudflare Worker](docs/language/worker.md). You can also [call Blasto from JavaScript](examples/browser/), [use CGI on a shared host](examples/browser/cgi/) or [put a server behind Apache or Nginx](examples/browser/proxy/).

**Where we want to go next**

- **Desktop and mobile apps.** Share the same logic with a Windows, Mac, Linux, iPhone or Android app. Each app should use the buttons and menus people expect on that device.
- **Embedded devices.** A tiny sensor should be able to turn on a warning light even without an operating system. We still need to build and [test this on a real device](PLAN.md#processor-coverage).

## How Docker picks the right binary

Docker selects a Linux image for your processor. The same image name works on both Intel and Apple Silicon Macs. Use [`blastoinc/blasto:0.7.0`](https://hub.docker.com/r/blastoinc/blasto/tags) for TypeScript-style Blasto or [build your own app image](examples/docker/).

## One request, several operating systems

We want the same code to download a catalog on a phone or a server. Each system could use its own network tools. A developer should be able to set a time limit, cancel a slow download and handle a missing file the same way everywhere.

## Pick how the work runs

**Source preview after 0.5.0.** A shop can handle several price requests at once with [server workers](docs/language/web.md#run-requests-in-parallel). One thread can already answer a customer while another is still sending a request. Extra workers let separate calculations run together.

A native command-line program normally uses one application thread. To double numbers in a list, `values.parallelMap(n => n * 2, 2)` uses up to two workers and keeps the results in order. Compare it with ordinary `map` on your own data. For small jobs the extra work of starting threads can take longer.

## Mix languages before rewriting them

Keep a working checkout system. Move one calculation into Blasto, compare the answers and switch only when the results agree. On [blasto.dev](https://blasto.dev/), three public examples run in a separate browser worker. They can read the inputs and print answers. They get no access to files or the network.

## What can realistically be converted?

Blasto [imports a small PHP function](docs/language/migration.md) with integer inputs and an integer result. The [comparison](examples/migration/) checks 606 prices. In this checkout you can [check the fix against PHP in a browser](docs/language/migration.md#check-the-repaired-cart-in-a-browser) and [keep the last working cart open while you edit](docs/language/migration.md#keep-the-cart-open-while-you-edit). An entire application also depends on databases, libraries and user sessions. The development build lists functions in a PHP file and explains which ones are blocked. Choosing one calculation brings along the helpers it needs. A familiar operation such as `json_encode` becomes [`JSON.stringify`](docs/language/syntax.md#built-in-functions) for supported values.

## Can Blasto build a real website?

**Our goal is to write all the logic for blasto.dev in `.blasto` files.** A Blasto function creates each section of our homepage. The build checks that native code and WebAssembly produce the same page. In the source checkout, the first article shows how one [HTML template](docs/language/syntax.md#html-templates) can fill both the website and phone menu previews. Change the day and both show the same side dish.

[Cloudflare serves the HTML](docs/CLOUDFLARE.md). The [greeting](https://blasto.dev/cloudflare/) runs on Cloudflare and the [cart](https://blasto.dev/#examples) runs in your browser. CSS handles layout. JavaScript still handles browser controls, starts the demos and checks incoming greeting requests. Node.js runs the build and test scripts. [See what remains](PLAN.md#write-the-website-in-blasto).

A shop can show everyone a price. Each buyer should see only their own receipts. Today anyone who can reach a [Blasto route](docs/language/web.md) can call it. Our goal is to require an access rule for each route and [test it with two buyers](PLAN.md#web-safety-checks).

## Ideas we're borrowing from other languages

We pair TypeScript’s familiar syntax with Rust’s memory checks, Go’s built-in tools and Python’s simple examples. We want Blasto to explain errors in terms of the code you wrote and make it easy to test a change before accepting it.

## How we'll know whether this helps

Give several models the same 50 bugs. Compare replacing a whole function with changing one expression. Count every retry and check each answer against extra tests the model never saw. Our goal is to use 25% fewer tokens per successful fix while passing at least as many of those tests. See the [engineering plan](PLAN.md) for the experiments.

People and coding agents should read the same library list. In a source build, `blasto doc --stdlib` prints each module, including Stripe, Slack and the other [service modules](docs/language/services.md), and `python3 scripts/generate-docs.py` writes the matching HTML, Markdown and JSON.

## How Blasto started

I was having dinner with my friend Charlie when, out of nowhere, he suggested I build my own programming language.

So I did. I called it Blasto.

I wanted a fast language that felt familiar to developers and made sense to small AI models. In our Slack conversations, developer [Serhii Antifieiev](https://github.com/serhii-antifieiev) encouraged me to settle on the syntax early. I started thinking about a harder question. How do you know the AI built what you actually meant?

[We tried six small models](benchmarks/open-model/typescript/). In one experiment, we made two changes to the language and tried the same AI answers again. Seven more programs compiled. All seven still failed their tests.

Those conversations with Serhii helped me see why Blasto had to grow beyond a language. AI can write the code in seconds. It can take an hour to decide which rules that code should follow. **What happens to that hour of thinking when someone rewrites the app?**

I want that work to stay with the project. The guide’s free ride is exactly the sort of detail a developer can miss and a business owner can explain in a sentence.

Chris Muench, creator of Blasto
