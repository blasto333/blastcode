# Blasto · An AI-native language built for speed

**Imagine asking AI to build a search box for your store.**

> “We have a million products. I want results as fast as I can type, even when the internet goes down.”

It’s the Saturday rush. There’s a line at the register and the Wi-Fi cuts out. The cashier types “blue mug” on the store laptop. The mug and its price pop up before anyone notices the connection is gone.

That’s what we’re building Blasto for. **AI helps you build the app. Your device runs it.** With the catalog on the laptop, you could search all day without waiting for an AI service or paying for each search.

## How Blasto helps AI write faster code

By the time the cashier types “blue,” thousands of products might match. Suppose the app spends most of its time sorting them all, even though the cashier only sees ten. The AI could try keeping track of the ten best matches as the app searches.

We want Blasto to show the AI where the app slows down, which part of the code it can change and what the results should look like. Then you could [compare both versions](PLAN.md#the-performance-demonstration) on the store laptop. Do the same ten products appear in the same order? Does the cashier see them sooner?

That’s what we mean by **AI-native**. Blasto would give the AI the rules it needs to make a change and give you a way to check the result yourself.

## What you can try today

[Run a program in your browser](https://blasto.dev/#examples) or [install the compiler](README.md). With [Blasto 0.2.1 from npm](https://www.npmjs.com/package/blasto/v/0.2.1), a single command runs your file. Type `blasto main.blasto`.

The [language guide](https://blasto.dev/docs/) gives you and your coding agent the same working examples. In the source preview, write what a function does just above its code. Blasto can [turn that into documentation](docs/language/documentation.md) for you or a short description with the exact inputs and output for an agent. If you change a type, the next build picks it up.

In the [source preview](examples/repair/), you can watch Blasto catch a mistake, try a saved AI suggestion and check that it works on your computer and in WebAssembly. You decide whether to keep the change. The store search and automatic fixes from a live model are still goals.

The [web example](docs/language/web.md) turns a Blasto function into a local web address. Ask it for a price and it sends back a number. The compiler puts the web server and your calculation in one executable. The computer running that file needs no Blasto, Rust or Node installation.

For developers and coding agents, the optional [Linux x64 SDK](docs/language/sdk.md) brings the compiler, linker and web libraries together. An agent can check its work offline without hunting for tools or downloading packages between attempts.

## Ideas we're borrowing from other languages

We like how Rust catches memory errors before a program runs, Go puts everyday tools in one place and Python makes common tasks easy to express. TypeScript can figure out many types from the code around them. Erlang can isolate a failing task so the rest of a service keeps running. We want to bring those ideas together in a language that costs less for AI to write and makes changes easy for people to check.

## One codebase, optimized for each target

Take that search engine from the laptop to a phone, a web store and a server. Each needs a different interface. The same query against the same catalog should still produce the same ten matches. We want teams to write and test the search logic once and compile it for each environment.

| Where it runs | What we want to ship | What matters most |
| --- | --- | --- |
| Servers and containers | Native executables for the target OS and processor | Throughput and tail latency under load |
| Windows, macOS and Linux desktops | A command or native library behind the application’s UI | Startup time, responsiveness and memory |
| iOS and Android phones | Ahead-of-time compiled libraries called from Swift or Kotlin | Offline operation, battery use and app size |
| Browsers | WebAssembly with JavaScript bindings | Download size, startup and time on the UI thread |
| Cloudflare Workers | WebAssembly with a small request handler using host APIs | CPU time, memory, cold starts and latency near users |

The target is native speed where machine code is available and measured performance on each WebAssembly host. Crossing a JavaScript boundary thousands of times can erase a fast computation’s advantage. Send one batch of search results to the interface instead of making a separate call for every product. On a phone, search a local index while offline and refresh it when the connection returns.

The build should identify unsupported features before deployment. If a package needs local disk on a Worker, the compiler should trace the dependency to the calling function and suggest a storage binding. Developers should be able to inspect what each build includes and which permissions it needs.

## One request, several operating systems

Imagine asking an AI assistant to fetch a product catalog. Today it might choose a different package, TLS configuration, timeout policy and error format for each platform. We want the application to express the request once. In this proposed API, the caller supplies an HTTP client with permission to reach the catalog.

```text
let response = await http.get(url)
```

The build target determines which implementation handles the call. Cross-compiling on a Mac for Linux would select the Linux client.

| Target | Proposed default behind `http.get` |
| --- | --- |
| Linux, including Linux containers | libcurl, linked as a library |
| Windows | WinHTTP |
| macOS and iOS | URLSession |
| Android | A platform HTTP client exposed through Kotlin or Java |
| Browser and Cloudflare Workers | The host's Fetch API |

A program should be able to set a deadline, cancel a request and bound the response size. An HTTP 404 is a response. A timeout is a transport error. Every adapter should pass the same tests for those distinctions. If a browser forbids a requested header or a Worker lacks a required native feature, Blasto should explain the restriction. The client must still obey host rules and verify TLS certificates.

That shared interface gives a model fewer platform decisions to guess at. It also lets a developer replace the network with a recorded response in a test.

## Pick how the work runs

Consider importing prices for 10,000 products. Waiting for suppliers and recalculating prices consume different resources.

| Proposed mode | How it would handle the import |
| --- | --- |
| Single-threaded, synchronous | Read a local file and process each record in order. No async runtime is needed. |
| Single-threaded, asynchronous | Overlap network requests on one event loop. While one supplier is slow, another can make progress. |
| Multithreaded, asynchronous | Run many independent requests on a bounded pool of threads. Only values safe to share or transfer may cross threads. |
| CPU parallelism | Split independent batches across cores and combine the results in a predictable order. |

Async I/O can hide waiting time. More cores can shorten CPU work if the computation outweighs scheduling and copying costs. We want to bound both kinds of work so one busy import cannot exhaust a container. On Cloudflare Workers, the host schedules requests and provides the event loop.

## Keep performance measurable

A developer can already inspect optimized assembly from a checkout.

```sh
blasto build examples/discount.blasto --release --emit=asm -o target/discount.s
```

Assembly shows what the compiler emitted for a particular processor. To learn whether a change helps, time the same workload on the same hardware and inspect allocations, latency and throughput. Our target is native execution within 10% of equivalent optimized Rust on selected workloads. We have yet to establish that result.

## How Docker picks the right binary

Both an Intel server and an Apple Silicon laptop can run the same command.

```sh
docker run --rm blasto333/blasto:0.2.1 doctor
```

Docker reads the tag’s image index and pulls the appropriate Linux compiler, Rust toolchain and linker. On Intel or AMD it normally chooses amd64. On Apple Silicon it chooses arm64. The resulting executables are specific to their architecture.

The [multi-stage example](examples/docker/) shows how to build an application twice, keep the tools out of the final images and publish those images under one tag. The new local server gives us a starting point for testing Nginx and Apache proxy setups. The same business rules could run in a Worker through WebAssembly.

## Mix languages before rewriting them

A PHP checkout should be able to keep its routes, database transactions and user sessions. A team could move just the price calculation into Blasto and call it through a typed interface. There is already a small example of mixed languages on [blasto.dev](https://blasto.dev/). [JavaScript](website/public/runner.js) loads compiled Blasto WebAssembly, collects its output and displays it in the browser.

For native programs, start with a narrow interface between modules. Declare types, who frees allocated memory, how errors cross the boundary and whether calls can block. For a dependency that needs its own runtime, keep it in a separate process with a typed request and response. That costs more per call, so send a basket of items together. Embedding arbitrary snippets inside a Blasto function would make ownership, debugging and deployment harder to reason about.

## What can realistically be converted?

An importer should produce editable Blasto, preserve behavior and identify every dependency it cannot remove. Start with pure functions whose inputs and outputs are known.

| Source | Good first candidates | Likely to need a library or the existing runtime |
| --- | --- | --- |
| PHP | Typed pricing and validation functions | Framework hooks, dynamic includes and implicit conversions |
| Python | Annotated calculations with known numeric bounds | Dynamic objects, arbitrary-size integers and native extensions |
| JavaScript or TypeScript on Node.js | Typed transformations of records | Dynamic prototypes, Node APIs and event-loop behavior |
| Java | Typed methods, enums and records | JVM reflection and framework services |
| C# and .NET | Value types and business rules | CLR reflection, framework services and native interop |
| Rust | Reuse reviewed crates through typed bindings | Macros, unsafe internals and complex lifetimes |

Our [worked comparison](examples/migration/) uses 64-bit PHP and a hand-written Blasto translation. The PHP rule is `intdiv($cents * (100 - $pct), 100)`. Blasto widens the multiplication to 64 bits before converting the final amount back to 32 bits. **PHP, native Blasto and WebAssembly agreed with an independent formula on all 606 cases tested.**

That gives us a test for a future importer. It leaves open questions such as whether an input can be null or a numeric string. PHP treats `"0"` as false. If a converter cannot preserve a rule like that, it should identify the exact line and keep the original path available. Full automatic application conversion is a much harder problem.

## What happens when AI gets it wrong?

Consider a half-price sale on an item that costs 101 cents. Rounding the discount down first and rounding the final amount down give different answers. Both programs compile. A useful repair starts with the business rule.

1. A test shows that the customer was charged 51 cents. The contract says to round the final amount down to 50.
2. The compiler supplies the model with the failing input, expected result, types and one editable expression. A pure calculation has no reason to receive network credentials or access to the checkout database.
3. The model proposes rounding the final amount after multiplying in a wider integer type. Independent tests check odd prices, large values, zero and full discounts on native and WebAssembly builds.
4. The model cannot edit the tests, relax permissions or approve its own release. A failed candidate is discarded. A passing candidate can be tried in development. Production changes follow the project's review and rollback policy.

**Try it today from source.** The [offline example](examples/repair/) includes a deliberately wrong answer and a saved edit. Blasto rejects a suggestion that fixes just one price but gets other prices wrong. The wider calculation passed 606 independently generated cases on both targets. No customer data or model account is needed.

The [Blasto Heal design](PLAN.md#blasto-heal) keeps recovery separate from repair. A service can return to a known good build immediately while a model investigates the failure in isolation.

## How we'll know whether this helps

Run the same 50 seeded bugs through three models. Compare edits to an entire function with edits to a single typed expression. Count every retry, the tokens spent, time to a passing build and failures on tests the model never saw.

Our first target is **25% fewer tokens per successful repair without a drop in hidden-test accuracy**. If shorter syntax makes repairs less reliable, we should keep the clearer form. The [engineering plan](PLAN.md) describes the experiments, safety boundaries and implementation phases.
