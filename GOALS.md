# Blasto · An AI-native language built for speed

**What if you could tell your coding agent exactly how fast your software needs to be?**

> Search a million products on this laptop. Return the best ten matches in under 50 milliseconds for 95% of searches. Make it work offline.

With Blasto, we want that request to become a native program **and a benchmark you can run yourself**. The compiler tells the agent which functions it can change. Tests check that the fastest version still finds the right products. A benchmark on your laptop decides whether the change is fast enough.

Then disconnect the model. The next million searches run as native code on your hardware, without an inference bill or a network round trip.

That’s the ambition behind Blasto. The 50 ms budget is an example of a requirement a developer could set. We haven’t measured that workload yet.

## How Blasto helps AI write faster code

Suppose a profiler shows that our search engine spends most of its time sorting every match. We only display ten. What if we kept the best ten as we scanned the catalog?

Blasto would give the agent the ranking function, its input and output types, the rule for breaking ties and the time spent sorting. The agent could try that idea by changing one function. The compiler would reject invalid edits. Tests would check that the same ten products appear in the same order. A benchmark would tell us whether the whole search got faster.

That’s why we want to build AI support into the language. The compiler already knows which types and operations are legal at each line. Sharing that information with a model could save tokens on every attempt. The developer gets a focused change to review and a measurement they can reproduce.

We would borrow Rust’s ownership checks, Go’s integrated tools, Python’s direct syntax, TypeScript’s local type inference and Erlang’s approach to isolating failures. We want a compact language that costs less to generate and a debugger that makes every change understandable to a person.

**What you can run today.** The [0.2.0 preview](README.md) compiles small, typed programs to native executables and WebAssembly. The compiler is written in Rust and generates Rust with unsafe code forbidden. You can inspect the generated assembly, get structured errors with `blasto check --json` and [run live examples in your browser](https://blasto.dev/#examples). The agent-driven optimization and repair loop is a design goal.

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
docker run --rm blasto333/blasto:0.2.0 doctor
```

Docker reads the tag’s image index and pulls the appropriate Linux compiler, Rust toolchain and linker. On Intel or AMD it normally chooses amd64. On Apple Silicon it chooses arm64. The resulting executables are specific to their architecture.

The [multi-stage example](examples/docker/) shows how to build an application twice, keep the tools out of the final images and publish those images under one tag. A future native HTTP service could sit behind Nginx or Apache. The same business rules could run in a Worker through WebAssembly.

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

The [Blasto Heal design](PLAN.md#blasto-heal) keeps recovery separate from repair. A service can return to a known good build immediately while a model investigates the failure in isolation.

## How we'll know whether this helps

Run the same 50 seeded bugs through three models. Compare edits to an entire function with edits to a single typed expression. Count every retry, the tokens spent, time to a passing build and failures on tests the model never saw.

Our first target is **25% fewer tokens per successful repair without a drop in hidden-test accuracy**. If shorter syntax makes repairs less reliable, we should keep the clearer form. The [engineering plan](PLAN.md) describes the experiments, safety boundaries and implementation phases.
