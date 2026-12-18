# Blastcode · Language and compiler plan

**Proposal for [blasto333/blastcode](https://github.com/blasto333/blastcode)**  
Starting point · [Initial README](https://github.com/blasto333/blastcode/commit/b05c75482d67452a4f60af9ea1d74dfafc328eef). All syntax, commands, and performance targets below are proposed.

[Deployment, concurrency, Docker, Workers and assembly targets](#10-deploy-one-web-application-across-hosts)

## Recommended first release

**Ship one complete workflow in v0.1.** Import a typed PHP pricing function, compile it to native Linux x86-64 and WebAssembly, catch a rounding bug, and verify a model's repair on both targets. A developer should be able to repeat the demonstration offline using a recorded model reply. This exercises the highest-risk parts of the design before building a full web framework.

### Build in this order

| Priority | Recommendation | Acceptance test |
| --- | --- | --- |
| 1 | Write the smallest useful language specification. Define integer widths, rounding, overflow, evaluation order, ownership and error behavior. Keep worked examples in the compiler test suite. | A valid program gives the same result in debug, release and Wasm builds. Invalid programs produce stable error codes and source locations. |
| 2 | Implement the compiler in Rust and generate safe Rust. Keep source locations through every transformation so a model can fix the original expression. | An ownership error in converted code points to the Blastcode expression and its original PHP source line. |
| 3 | Give models and editors one versioned interface through `blast check --json`. Include error codes, expected types, allowed operations and the source revision. | Two different provider adapters can consume the same diagnostic. An old reply fails cleanly after the source changes. |
| 4 | Make failed repairs reproducible with `blast replay`. Save a minimized input, toolchain version, fixture references and patch. Use synthetic examples by default and exclude credentials and raw production bodies. | With networking disabled, replay reproduces the original failure, checks the repair and detects any attempt to perform a live write. |
| 5 | Measure generation, compilation and execution separately. Publish raw benchmark inputs and results with each release. | A contributor can rerun the [first experiment](#first-experiment) and identify whether a slowdown came from model calls, compilation or the generated program. |

### A concrete correctness check

For the discount example, compare against an independent formula that subtracts the discount rounded **up** from the original amount. Use 64-bit integers for the reference calculation and run the PHP fixture on a 64-bit build. Test every percentage from 0 through 100 against each amount below, for 606 cases in total.

```text
amounts = [0, 1, 99, 100, 101, 4294967295]
expected = cents - ((cents * pct + 99) div 100)
```

Here `div` means integer division. Require the PHP reference, native executable and Wasm module to agree on all cases. Check invalid percentages separately. A repair that returns the right answer for the reported example but breaks another case must fail.

### After the core works

- **Make deployment compatibility visible before building.** Have `blast doctor --target=cloudflare-workers` trace unsupported dependencies to the importing function. For a native libcurl dependency, suggest the portable HTTP client and explain any options Fetch cannot preserve.
- **Review permission changes like API changes.** Compare the network, file, database and model access of a candidate build with the previous release, including transitive dependencies. Block automatic repair if the update expands access.
- **Generate OpenAPI from typed routes.** Use one set of request and response types for validation, API documentation and client bindings. Run the same contract tests against Docker, Apache, Nginx and a staging Worker.
- **Start migration with one read-only endpoint.** Compare the PHP and Blastcode responses on sanitized fixtures, then route a small share of traffic to the new service. Keep a switch back to PHP until error rates and latency meet the application's existing requirements.

Keep direct LLVM emission, a public package registry and additional language importers on the [roadmap](#6-build-sequence-and-acceptance-criteria). Revisit them when profiling shows a compiler bottleneck, teams need to distribute packages, or the PHP conversion suite demonstrates reliable coverage, respectively.

## 1. What to prove

A model should be able to generate, check, and repair one unit of a program with very little context. A compiled program should run at close to the speed of equivalent hand-written Rust with the model disconnected. Measure both claims independently.

Build one demonstration first, starting with a function imported from PHP. A command-line tool, a JSON endpoint, and a browser playground all use the same function to calculate a price after a discount. Seed a rounding bug. Show the failing input, the minimal context the compiler sends to a model, the patch, the independent checks, and the switch to a new development server. Disconnect the model and run all three programs again.

## 2. Give models a compiler interface

Use a small, unambiguous grammar with one canonical spelling per operation. Keep ordinary names when they convey intent. Compare terse and familiar syntax across tokenizers before freezing the format. Keep a compact text representation in Git. Parse it into a typed tree and give models operations to change a function, fill an expression, and request a signature. A generated view can expand names and show inferred types for debugging.

Illustrative incomplete program, with a typed hole named body. The contract uses mathematical integers and the result rounds down to whole cents.

```text
fn due(cents:u32,pct:u8)->u32 !pure
  requires pct <= 100
  ensures result == floor(cents * (100 - pct) / 100)
  { ?body }

test due(101,50) == 50
test due(4000000000,25) == 3000000000
```

The compiler knows the expected type, local values, ownership state, constraints, and allowed effects at each hole. During editing, it checks the rest of the program. Release builds reject unresolved holes. If the implementation subtracts a rounded discount, the first test produces 51 instead of 50. If the multiplication uses 32 bits, the second test catches overflow.

Example compiler request and model reply, with an abbreviated revision ID.

```json
{"id":"due.body","rev":"84af","want":"u32","locals":["cents:u32","pct:u8"],"effects":[],"requires":["pct<=100"],"contract":"floor(cents*(100-pct)/100)","failure":{"args":[101,50],"got":51,"want":50}}
```

```json
{"id":"due.body","rev":"84af","replace":"checked_u32((u64(cents)*(100-u64(pct)))/100)"}
```

Here checked_u32 traps on an out-of-range result. The input bound keeps this result in range. Validate untrusted inputs at the HTTP boundary before calling due. Keep a runtime check unless the compiler can establish the precondition. Start with executable contracts and property tests. Document which properties are proved, checked at runtime, or only sampled.

For larger edits, include only the necessary type definitions, callees' signatures, and minimized examples. Support structured responses when available and a plain-text adapter with strict parsing otherwise. Use stable declaration IDs plus a full source hash to reject stale edits. A model only gets permission to edit the selected subtree.

## 3. Execution and safety

```text
Blastcode source or structured edit
  → parse, resolve names, check types, ownership and allowed effects
  → typed intermediate representation
  → generated safe Rust with source mapping
  → rustc and LLVM
  → native executable, library, assembly listing or WebAssembly
```

- Begin with Linux x86-64, then test ARM64 and browser WebAssembly. Use a pinned Rust toolchain. Cache compiled dependencies and use incremental checks in development. Optimize release builds separately.
- Generate a Rust crate with unsafe code forbidden and a small reviewed support library. Map generated diagnostics back to original expressions. Restrict macros, build scripts and dependencies to approved inputs. Generated code must pass Rust checks even when the Blastcode checker misses an error.
- Move owned values by default. Permit scoped shared borrows or one exclusive borrow. Initially disallow references escaping their owner, raw pointers, user-defined unsafe blocks, and shared mutable global state. Use checked indexing, explicit copies, deterministic cleanup, Option and Result. Define overflow consistently across debug and release, with explicit wrapping operations.
- Add records, tagged unions, pattern matching, modules, generics, strings, byte slices, vectors and maps. Start with synchronous functions. Later add structured tasks with cancellation, bounded queues and ownership transfer across tasks.
- Track I/O in signatures. Pure code cannot reach networking, the clock, randomness, files or inference. Pass explicit handles for permitted operations. Enforce external restrictions with process isolation and OS permissions as well.
- Inspect release assembly and allocation counts on hot paths. Prefer contiguous data, preallocated buffers, and borrowing over copying. Measure link-time optimization and profile-guided optimization on real workloads. Only add a direct backend if profiling identifies a specific limitation and independent safety checks are ready.

## 4. Web and packages

| Need | First implementation |
| --- | --- |
| Server | Native executable with routing, typed JSON validation, request limits, deadlines and structured errors using an existing Rust HTTP stack |
| Browser | Compile shared logic to WebAssembly. Use generated JavaScript bindings for the DOM, Fetch and promises. Keep large data transfers across that boundary infrequent. |
| Outbound HTTP | A common portable client interface backed by libcurl on native and Fetch in browsers. Expose native-only options separately. Browser origin and header restrictions still apply. |
| Package management | Start with local modules and a curated adapter catalog. Lock versions, source hashes, target support, native dependencies, licenses and required capabilities. Provide a frozen offline build from cached sources. |
| Native C library | Wrap a narrow API in a reviewed adapter that owns handles, validates lengths and manages callbacks and cleanup. Prefer a fixed-signature shim for variadic libcurl calls. |

The curl command is an application. Import libcurl for HTTP. Link its existing machine code or compile pinned source and its required dependencies for the target. A static build can bundle compatible libraries subject to platform, TLS and license constraints. An assembly listing for the application does not automatically include linked dependencies. Compile dependency sources separately for their listings or disassemble the final linked binary to inspect bundled code.

A wrapper can enforce correct use of a C API. It cannot guarantee the library's internal memory safety. Offer a separate restricted worker process for risky native dependencies and a safe-language HTTP implementation for deployments that exclude in-process C. Avoid promising arbitrary package conversion. Each runtime and ABI needs a supported integration.

## 5. Generation and automatic repair

Provide three distinct operations. **Generate** accepts a signature, examples and constraints and fills holes. **Watch** runs checks on changes and repairs reproducible failures. **Infer** is an optional runtime library call with an explicit model capability, typed output validation, timeout, budget and error path. Builds and ordinary binaries work offline without model access.

1. Run deterministic diagnostics and safe mechanical fixes first. Use compile errors, contracts, property tests, fuzzing and sanitized runtime reports to find failures. Minimize a reproducible example where possible.
2. Send the smallest permitted context to a configured local model or hosted provider. Default private projects to local processing until a remote provider is enabled. Redact secrets and treat logs and package text as untrusted data.
3. Validate the reply against the allowed operation and current revision. Reject changes to tests, contracts, permissions, dependencies and public interfaces in automatic mode. Reject attempts to disable checks.
4. Compile and test in an isolated, resource-limited environment without credentials or network access. Use fixtures for I/O. Run the original failing case, independent regression tests, and relevant performance checks. Stop after two failed model attempts or an earlier cost limit. Preserve the diagnostic and the last working binary.
5. In development, start a replacement process, check readiness, direct new requests to it, and drain old requests. Retain rollback and a patch history. Require explicit handling for state changes, migrations and irreversible side effects. Never replay a real payment or write to test a fix.
6. In production, recover service through known-good rollback or isolation. Send proposed source fixes through review, staged rollout and monitoring. Passing tests cannot certify intent or detect every logic error.

## 6. Build sequence and acceptance criteria

| Phase | Work | Exit test |
| --- | --- | --- |
| 0 · Baseline | Pin toolchain, hardware and workloads. Build the reference Rust implementation and a model evaluation harness. | Repeated runs record tokens, elapsed time, correctness, memory and throughput. |
| 1 · Native core | Implement parser, types, ownership subset, arithmetic, functions, tests, diagnostics, Rust emission and build commands. | Compile the discount CLI and inspect assembly. Reject use-after-move, aliasing, missing error handling and unresolved holes. Test arithmetic boundaries. |
| 2 · Model interface | Add holes, scoped patching, two provider adapters and isolated test runs. | Repair the rounding bug while rejecting a stale patch, an edit to tests, and an unauthorized effect. Run the experiment below. |
| 3 · Web | Add records, JSON, native routing, single-threaded async, WebAssembly bindings, Docker, proxy templates, a Workers adapter and a development supervisor. | Match shared fixtures across native, browser, Docker, reverse proxies and Workers. Bad builds leave the previous server running. |
| 4 · Packages | Add locked imports and a libcurl adapter. | Rebuild from a populated offline cache. Test timeouts, cancellation, certificate errors, response limits and unsupported browser features. |
| 5 · General use | Extend collections, generics, multithreaded async, CPU parallelism and tooling. Profile and optimize measured bottlenecks. | Ship a file-processing CLI and a concurrent API client alongside the web demo. Run the suite on a second architecture. |

### First experiment

Run 50 seeded bugs across three models with the same retry budget, examples and independent hidden tests. Compare whole-function edits with typed-hole patches on the same language. Separately compare compact and familiar spelling with identical semantics. Include hand-written Rust for runtime comparisons and model-edited Rust for development comparisons. Charge all context, tool responses and retries. Count failed attempts in total cost. Report results by model and bug category.

| Metric | Proposed decision rule |
| --- | --- |
| Correctness | Require no observed drop in hidden-test pass rate. Report uncertainty and expand the sample if ambiguous. |
| Model efficiency | Target 25% fewer total input and output tokens per successful repair, including failed runs in the numerator. Also measure time to first passing build and cost. |
| Native runtime | Target elapsed time within 10% of equivalent optimized Rust on CPU and JSON workloads using the same algorithms, libraries, hardware and flags. Track peak memory and allocations independently. |
| Web and build speed | Record warm and cold build times, p50 and p99 request latency, throughput, and WebAssembly size and startup. Use a controlled local HTTP fixture. |

These are targets for deciding what to keep. No benchmark results exist yet.

## 7. Additional ideas worth testing

- **Compiler-generated package guides.** Export a versioned set of signatures, ownership rules, examples and failure modes from installed packages. Give models the exact available APIs.
- **Cost budgets in tests.** Fail a hot-loop benchmark when a patch introduces an allocation. Surface the allocating expression in model diagnostics.
- **Differential replay.** Run the same generated inputs through native and WebAssembly builds and minimize any disagreement into a regression test.
- **Validated optimization proposals.** Let a model propose a faster implementation of a pure function. Compare it to a reference on boundary cases and randomized inputs, benchmark it, and retain the original on uncertainty.

## 8. Convert existing projects and reuse their packages

Start with PHP business logic. Make a PHP application able to adopt one converted function at a time. Distinguish three outcomes in every migration report.

- **Native conversion.** Parse the original program, resolve types and behavior, then emit editable Blastcode. The resulting module can run without its old runtime after its dependencies are also converted or replaced.
- **Native binding.** Call an existing compiled library through an approved adapter. This keeps the underlying implementation and its trust requirements.
- **Runtime bridge.** Run unsupported features in the original environment behind a narrow, typed interface. Report every such dependency. Use a restricted worker process by default for legacy or untrusted code. Batch calls to avoid overhead.

| Source ecosystem | Initial conversion scope | Retain or bridge until supported |
| --- | --- | --- |
| PHP / Composer | Typed scalar functions, records, explicit arrays and request validation | Dynamic includes, magic methods, variable variables, framework lifecycle and extensions |
| Python / PyPI | Annotated functions, loops and collections with explicit number semantics | Dynamic imports, monkey patching, native extensions and arbitrary Python objects |
| JavaScript / TypeScript / Node / npm | Type-checked pure TypeScript first, then constrained JavaScript | Prototype mutations, dynamic loading, Node-specific APIs and event-loop behavior |
| Java / JVM | Typed methods, records, enums and explicit collections | Reflection, dynamic class loading and JVM frameworks |
| C# / .NET / NuGet | Typed methods, value types, records and simple generics | Reflection, dynamic dispatch requiring the CLR, framework services and native interop |
| Rust / Cargo | Start with reviewed safe crate adapters. Translate a small source subset only when useful. | Procedural macros, unsafe internals and unsupported ownership patterns |

### Conversion pipeline

1. Pin the original language version, dependencies, platform and configuration. For PHP include strict typing, integer width and error settings. Inspect source before executing any project code.
2. Parse with an established language frontend, record source locations, and build a dependency graph. Classify each function as convertible, dependent on an adapter, or blocked. Prefer deterministic translation rules. Use a model to suggest mappings for ambiguous cases and explain remaining gaps.
3. Model semantics explicitly. PHP arrays preserve key order and can coerce keys. Missing keys and null values differ. The string "0" is false in PHP. Python integers can grow beyond 64 bits. JavaScript numbers can lose integer precision. Preserve behavior, provide a compatibility helper or report a blocker. Never silently choose a different meaning.
4. Run original and converted functions on the same inputs inside separate isolated environments. Compare output values and types, exceptions, warnings and observable effects against fixtures. Freeze time and randomness. Keep independent requirements tests because the old implementation can contain bugs.
5. Produce a per-function report with test evidence, remaining runtime dependencies, performance, and unresolved security findings. Separate intentional bug fixes from compatibility changes. Keep the original available for rollback.
6. Switch one route at a time. Compare read-only results in parallel before serving traffic. Use fixtures for writes. Remove the old runtime only when the dependency report is clear.

Proposed first commands

```sh
blast import php ./app --report
blast convert php ./app/src/Pricing.php --out ./converted
blast compare ./app/src/Pricing.php ./converted --fixtures ./cases
blast build ./converted --native-only
```

The last command should fail if a legacy interpreter or managed runtime is still required. It should also list linked native libraries. For the first milestone, take 20 PHP functions, include intentionally unsupported constructs, and require either a verified conversion against the fixture suite or a precise diagnostic. Track coverage separately so rejecting everything cannot count as success. Aim to convert at least 15 of the 20 chosen functions, including the discount example. Expand coverage based on observed failures.

## 9. Security guarantees and limits

Treat inputs, converted code, third-party packages, model replies and generated programs as untrusted. Protect application data, credentials, the build environment and deployment authority. Memory safety is one layer. Authorization mistakes, compromised dependencies, resource exhaustion and incorrect business rules remain possible.

| Control | Acceptance test |
| --- | --- |
| Safe core with checked access, ownership and explicit arithmetic | Invalid borrows fail compilation. Out-of-range input produces a controlled error or trap. |
| Deny external effects by default and require narrow capabilities | A pricing function cannot read environment variables, browse files, open a socket or call a model. A permitted HTTP client cannot follow a redirect outside its approved destinations. |
| Typed, parameterized SQL and context-aware HTML escaping | Request data remains a bound value in queries and is encoded for the output context. Raw escape hatches require explicit review. |
| Explicit route access policy | A route lacking an access declaration fails the build. Test cross-account access with separate identities. A public route must be marked public. |
| Locked dependencies and isolated builds | A modified dependency fails hash verification. Package install scripts cannot access credentials. Record provenance and a software bill of materials. |
| Resource isolation | Generated code runs in a worker with enforced CPU, memory, file, output and time limits. A stalled worker can be terminated without losing the serving process. |
| Repair isolation and signed releases | A model cannot approve a dependency, change security policy, sign a build or deploy its own patch. Production accepts only verified release artifacts. |

Use maintained libraries for TLS, authentication and cryptography. Keep signing keys outside the compiler and model environment. Compile-time effect checks rely on trusted implementations and adapters. Enforce policy separately at runtime through restricted workers and host controls. For high-risk converted code, consider a WebAssembly sandbox with explicitly provided host functions and resource limits. A sandbox cannot protect data the host deliberately grants to the program.

### Revised implementation order

Add security controls at each phase. Define the trust model and build isolation in phase 0. Include the PHP parser and pure-function comparison harness alongside phases 1 and 2. Use the first converted PHP function for the phase 3 web demo. Add package bridges in phase 4. Expand to other language frontends after the PHP acceptance suite passes. Keep each language's semantic tests independent of the shared compiler backend.

## 10. Deploy one web application across hosts

Put the HTTP handler in the application. Put the listener, event loop, host APIs and shutdown logic in a target adapter. A portable web module exports a handler and declares the capabilities it needs. It never binds a port itself. The same module can serve a route behind Apache, behind Nginx or inside a Cloudflare Worker.

```text
@GET "/price"
fn price(q:PriceQuery)->HttpResponse !pure {
  if q.pct > 100 { return status(400) }
  json({cents:due(q.cents,q.pct)})
}
```

Generate request parsing and response serialization from the types. Define query fields as decimal unsigned integers, reject missing, repeated or out-of-range fields, and return a consistent 400 response. Add a second route with a delayed test HTTP dependency to prove the async implementation yields while waiting. Use the same fixtures on every server host.

### Build outputs

| Deployment | Proposed output | Who runs it |
| --- | --- | --- |
| Linux server | Native executable with a built-in HTTP adapter | An ordinary process under systemd, Docker or another supervisor |
| Docker | Multi-platform OCI image for linux/amd64 and linux/arm64 | Docker, Compose or Kubernetes selects the matching image |
| Apache or Nginx | Native HTTP service plus an example reverse proxy configuration | The proxy handles public ports and TLS. Blastcode serves an internal endpoint. |
| Cloudflare Workers | Precompiled WebAssembly, an ES module exporting fetch, and Wrangler configuration | Cloudflare dispatches requests and provides Fetch and service bindings |
| Browser | WebAssembly and JS bindings for functions, promises and host APIs | Browser main thread or a Web Worker for CPU-heavy logic |
| WASI | Separate command-line Wasm module for a declared WASI version | A compatible runtime such as Wasmtime |
| Assembly | Target-specific assembly listing for the generated module | A developer inspects it or uses the target assembler and linker |

A Docker image is a packaging choice. The Workers profile is an event-driven WebAssembly build with its own host imports. It does not load the Docker image. A browser module, a WASI executable and a Worker can share core logic, but their host interfaces differ.

### Concurrency is a separate choice

| Execution mode | Where to use it | Behavior |
| --- | --- | --- |
| sync | CLI tools and deterministic jobs | One application thread, no async executor. Reject reachable async operations. |
| async-local | Single-threaded servers, browsers and Workers | One executor thread or host event loop. Requests overlap while waiting for I/O. |
| async-pool | Native services | Bounded number of executor threads with asynchronous I/O. Tasks crossing threads must hold thread-safe values. |
| parallel | Native CPU-intensive functions | Explicit bounded parallel operations on independent data, usable from synchronous or asynchronous native code. |

Single-threaded means one thread for application work. A host or external library may have internal threads. For strict single-threaded execution, exclude libraries that spawn threads and reject parallel operations. In async-local mode prohibit blocking library calls on the event loop. On native pool builds, isolate blocking calls in a bounded worker pool. Put limits on queued tasks, in-flight requests and buffered bytes. Propagate deadlines, cancellation and backpressure. Use a common CPU budget for executor and compute pools to avoid oversubscription in containers.

For Workers use async-local with a wasm32-unknown-unknown module. Scale through independent invocations and host-managed isolates. Keep per-request state separate and store durable state outside the isolate. Use Fetch for outbound HTTP and explicit bindings for optional services such as D1, R2, KV and Durable Objects. Generate the JavaScript glue for async results and streaming bodies. Package the compiled Wasm module as a build artifact. Check current platform limits for startup, bundle size, CPU and memory during release. No native libcurl, local daemon, shared-memory thread pool or persistent local disk dependency belongs in the portable Worker handler.

For the web browser, use a Web Worker to keep heavy computations off the UI thread. Make shared-memory Wasm threads a later opt-in profile requiring appropriate browser support and cross-origin isolation. Cloudflare Workers and browser Web Workers have different APIs.

### Proposed command examples

```sh
blast run --mode=sync
blast serve --mode=async-local --listen=127.0.0.1:3000
blast serve --mode=async-pool --threads=4 --listen=127.0.0.1:3000
blast package docker --platform=linux/amd64,linux/arm64
blast build --target=cloudflare-workers
blast build --target=browser
blast build --target=wasm32-wasip1
blast build --release --target=x86_64-unknown-linux-gnu --emit=asm
blast build --release --target=aarch64-unknown-linux-gnu --emit=asm
blast build --release --target=riscv64gc-unknown-linux-gnu --emit=asm
```

### Native deployment details

For Docker, generate a multi-stage Dockerfile with a pinned builder, minimal non-root runtime, the required shared libraries and CA certificates, and an executable entry point that receives SIGTERM. Bind to 0.0.0.0 inside the container, read PORT, log to stdout/stderr, expose readiness and liveness routes, and drain active requests on shutdown. When a host proxy is the only consumer, publish the port on loopback, for example with `-p 127.0.0.1:3000:3000`. When both processes run in Compose, use a private network and the service DNS name in the proxy configuration.

For Nginx, place this example in a server block on the same machine as the application. It assumes Nginx is the public ingress.

```nginx
location / {
    proxy_pass http://127.0.0.1:3000;
    proxy_http_version 1.1;
    proxy_set_header Host $host;
    proxy_set_header X-Forwarded-Proto $scheme;
    proxy_set_header X-Forwarded-For $remote_addr;
}
```

For Apache HTTP Server, enable mod_proxy and mod_proxy_http and place this in the virtual host.

```apache
ProxyRequests Off
ProxyPreserveHost On
ProxyPass        "/" "http://127.0.0.1:3000/"
ProxyPassReverse "/" "http://127.0.0.1:3000/"
```

Configure TLS, trusted proxy addresses, header sanitization, timeouts and body limits for each installation. Ignore forwarded identity headers from untrusted senders. Add dedicated tests for streaming responses and upgrades before advertising SSE or WebSocket support. A FastCGI adapter can follow if hosting providers require it.

### Processor coverage

A target includes an instruction set, OS, ABI and enabled CPU features. Use the Rust toolchain's LLVM backends initially. Track assembly emission, object generation, linking and tested execution as separate support levels. Building a fully linked executable may require a target standard library, linker, sysroot and compatible versions of every native dependency. An assembly listing alone proves none of those runtime requirements.

Start with Linux x86-64 and ARM64. Add RISC-V 64 as the first portability check. Expand to Windows and macOS with platform-specific CI. For microcontrollers, plan a separate freestanding subset with explicit startup, memory layout and device support. Default distributed builds to a portable CPU baseline within each architecture. Reserve host-specific tuning for known hardware. WebAssembly provides a fallback where a suitable runtime exists. A new instruction set without a supported backend still needs a compiler port.

### Release tests

1. Run the price route on native Linux, both Docker architectures, through Apache and Nginx, and under Wrangler locally. Confirm concurrent requests, outbound HTTPS, streaming, cancellation and request isolation on a staging Worker before claiming hosted compatibility. Verify identical status codes and JSON for valid and invalid requests, including the rounding and overflow cases.
2. Compare the browser and WASI versions of the pure function with the same fixture corpus. Test native assembly generation separately from cross-linking and execution on hardware or emulation.
3. Demonstrate two concurrent requests completing around a controlled I/O wait on one executor thread. Measure CPU parallelism separately on multiple cores. Test queue saturation, cancellation, clean shutdown and slow clients.
4. Reject a Worker build that requires a native-only package or OS threads. Report the exact dependency chain and a supported alternative. Never silently replace required parallel execution with serial work.
5. Verify the final image runs as a non-root user, respects CPU limits and drains requests on SIGTERM. Test that only authorized proxies can supply client identity information.

### Roadmap integration

In phase 0 define a target capability matrix. In phase 1 emit native assembly and compile a pure function to Wasm. During phase 3 ship async-local, the native HTTP adapter, reverse proxy examples, Docker packaging and the Workers prototype. Add async-pool and CPU parallelism with ownership tests in phase 5. Expand the support matrix only as each target passes the release tests.

### Implementation references

- [Rust platform support](https://doc.rust-lang.org/rustc/platform-support.html)
- [Cloudflare Workers WebAssembly](https://developers.cloudflare.com/workers/runtime-apis/webassembly/) and [platform limits](https://developers.cloudflare.com/workers/platform/limits/)
- [Docker multi-platform builds](https://docs.docker.com/build/building/multi-platform/)
- [Apache reverse proxy guide](https://httpd.apache.org/docs/2.4/howto/reverse_proxy.html) and [Nginx proxy module](https://nginx.org/en/docs/http/ngx_http_proxy_module.html)
