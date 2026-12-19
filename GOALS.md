# Why Blasto? Language goals

A price is 101 cents. Apply a 50% discount and round the amount due down to a whole cent. Should the customer pay 50 or 51 cents?

Rounding the amount due down gives 50. Rounding the discount down first and subtracting it gives 51. A language model can easily write either calculation. Both can compile, look reasonable in review and agree on every even price. **The useful thing to tell the model is which rule matters, where it failed and what it may change.**

Blasto is a general-purpose language project built around that idea. We want a model to work on a small piece of a program, a compiler to check its work, and the finished program to run efficiently with the model disconnected.

**What works today.** The [0.2.0 preview](README.md) compiles small, typed, single-file programs into native executables or WebAssembly. The compiler is written in Rust. It translates Blasto into Rust with unsafe code forbidden and invokes the Rust compiler. You can inspect the generated Rust and assembly, run the [pricing example](examples/discount.blasto) or [try it in a browser](https://blasto.dev/#examples).

**Why a language for AI?** A general chat prompt has to explain the intention, the APIs in scope, the project’s rules and how to tell whether an answer worked. In Blasto, we want those facts to live alongside the program and stay available to any model. A compact grammar, typed edits and machine-readable errors could reduce how much code a model needs to read and regenerate. A developer should still be able to inspect, test and change every result.

The following sections distinguish that design from the pieces you can try today.

## One codebase, optimized for each target

A store might need the same pricing rule on a server, a cashier’s laptop, a phone with no signal and a web checkout. A customer should get the same answer in all four places. We want a team to write and test that rule once, compile it for each environment and keep the interface appropriate to the device.

| Where it runs | What we want to ship | What matters most |
| --- | --- | --- |
| Servers and containers | Native executables for the target OS and processor | Throughput and tail latency under load |
| Windows, macOS and Linux desktops | A command or native library behind the application’s UI | Startup time, responsiveness and memory |
| iOS and Android phones | Ahead-of-time compiled libraries called from Swift or Kotlin | Offline operation, battery use and app size |
| Browsers | WebAssembly with JavaScript bindings | Download size, startup and time on the UI thread |
| Cloudflare Workers | WebAssembly with a small request handler using host APIs | CPU time, memory, cold starts and latency near users |

The target is native speed where machine code is available and measured performance on each WebAssembly host. Crossing a JavaScript boundary thousands of times can erase a fast computation’s advantage. A batch of prices should cross once. A phone can calculate a quote offline, while the server independently validates the final price before charging anyone.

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

## Give the model a smaller job

We would borrow Rust's ownership checks, Go's integrated tools, Python's direct expression of common operations, TypeScript's local type inference and Erlang's approach to isolating failures. We also want source-level debugging, profiling and deterministic builds so a person can reproduce a model’s change without the model. Here is how a repair could work.

1. A test shows that the customer was charged 51 cents. The contract says to round the final amount down to 50.
2. The compiler supplies the model with the failing input, expected result, types and one editable expression. A pure calculation has no reason to receive network credentials or access to the checkout database.
3. The model proposes rounding the final amount after multiplying in a wider integer type. Independent tests check odd prices, large values, zero and full discounts on native and WebAssembly builds.
4. The model cannot edit the tests, relax permissions or approve its own release. A failed candidate is discarded. A passing candidate can be tried in development. Production changes follow the project's review and rollback policy.

The [Blasto Heal design](PLAN.md#blasto-heal) keeps recovery separate from repair. A service can return to a known good build immediately while a model investigates the failure in isolation.

## How we'll know whether this helps

Run the same 50 seeded bugs through three models. Compare edits to an entire function with edits to a single typed expression. Count every retry, the tokens spent, time to a passing build and failures on tests the model never saw.

Our first target is **25% fewer tokens per successful repair without a drop in hidden-test accuracy**. If shorter syntax makes repairs less reliable, we should keep the clearer form. The [engineering plan](PLAN.md) describes the experiments, safety boundaries and implementation phases.
