# Local HTTP routes

Serve a greeting from your computer. Save this as `greeting.blasto` in the [Blasto checkout](https://github.com/blastoinc/blasto).

```blasto
/// Return the greeting for the home page.
@GET("/", "message")
function hello(): string {
    return "Hello, Blasto!";
}

function main(): void {
    console.log(hello());
}
```

```output
Hello, Blasto!
```

Running the program calls `main` and prints the greeting. Serving it calls `hello` whenever a browser requests `/`. The word `message` names the field in the JSON response.

## Check what is public

Anyone who can reach a Blasto `@GET` route can call it. A menu price is public. A guest’s receipt belongs behind a sign-in and an ownership check in the host app. A receipt number alone cannot tell you who is asking. Keep private data out of URLs, source files and public replies.

**Source preview after 0.5.0.** The menu app below should expose exactly one path. Check it without running the app, then build it with the same check.

```sh
target/release/blasto check examples/menu.blasto --expect-get /menu --json
target/release/blasto build examples/menu.blasto --emit=worker --expect-get /menu -o target/menu-worker
```

The check prints `{"ok":true}`. If a change adds a second route, Blasto stops and points to its `@GET` line. A missing path also fails. Review the change before updating the list. For two routes, repeat the option, as in `--expect-get / --expect-get /price`. Order does not matter. Duplicate paths and wildcards are errors.

Use the same check with `serve`, `doctor --target=cloudflare-workers` or a server, CGI or Worker build. Use it separately from `check --suggest`. It compares public paths only. It cannot spot a change to what an existing route returns. Omitting the option keeps all declared routes available. The generated OpenAPI description marks the API as public with `security: []` on each operation.

Handlers take numbers, calculate and return JSON. They have no shell, login or cookie API. In the source preview, a handler can [call a web service](http.md#use-it-in-a-web-server) with `blasto:http` or read a [SQL](sql.md), [PostgreSQL](postgres.md), [MySQL](mysql.md) or [MongoDB](mongodb.md) database. It can also use a [Redis](redis.md) or [Memcached](memcached.md) cache, send a message with [Kafka](kafka.md), [RabbitMQ](rabbitmq.md) or [SQS](sqs.md), [encrypt text](crypto.md) with `blasto:crypto`, call [AWS](aws.md), [Google Cloud](gcp.md), [Azure](azure.md), [DigitalOcean](digitalocean.md) or [Cloudflare](cloudflare.md), keep a file in [S3](s3.md) or [R2](r2.md), look up a user with [Supabase](supabase.md), [Firebase](firebase.md), [Auth0](auth0.md) or [Clerk](clerk.md), report a problem with [Datadog](datadog.md), [Sentry](sentry.md) or [PagerDuty](pagerduty.md), or read files from [Bunny Storage](bunny.md), [Dropbox](dropbox.md) or [Google Drive](gdrive.md). It can also call a [web service module](sdks.md) such as OpenWeather. It can also read [Gmail](gmail.md), [Outlook](outlook.md) or [Fastmail](fastmail.md), or call the other REST modules. The [core modules](core-modules.md) read local files, settings and the clock, [start another program](core-modules.md#other-programs) without a shell and [share values](core-modules.md#shared-values) between visits. They also read [CSV](core-modules.md#spreadsheets), [YAML](core-modules.md#settings-in-yaml) and [TOML](core-modules.md#settings-in-toml). A separate host must enforce access rules and protect sessions. For HTML, insert values as text with [HTML templates](syntax.md#html-templates). Ordinary strings can contain markup.

In this preview, JSON replies from Blasto’s HTTP, CGI and Worker adapters ask browsers to block scripts and framing and omit referrers. They also disable caching and content sniffing. These headers cover application replies, including errors. Check the final headers at your host too. A page that displays the JSON needs its own protections.

## Start the server

Use Blasto 0.5.0 with Rust 1.88+, Cargo and a native linker. The first server build downloads any missing HTTP libraries. From the repository root, run these commands.

```sh
cargo build --release --locked
target/release/blasto run greeting.blasto
target/release/blasto serve greeting.blasto --port 3000
```

With the [offline Linux x64 SDK](sdk.md), skip the Cargo step and use `./bin/blasto` in place of `target/release/blasto`.

Wait for `Listening on http://127.0.0.1:3000`. Open that address in your browser or run this command in another terminal.

```sh
curl -sS http://127.0.0.1:3000/
```

```json
{"message":"Hello, Blasto!"}
```

Stop the server with Ctrl+C.

## Find a menu item

The [menu](https://github.com/blastoinc/blasto/blob/main/examples/menu.blasto) has tea and soup. Ask for a third item and the app says `No item here.` The next person can still look up the soup.

```blasto
/// Look up a menu item by position, starting at zero.
@GET("/menu", "item")
function menu(position: u32): string {
    const names = ["Tea", "Soup"];
    if (const name = names[position]) { return name; } else { return "No item here."; }
}

test(menu(0) === "Tea");
test(menu(1) === "Soup");
test(menu(2) === "No item here.");

function main(): void {
    console.log(menu(1));
    console.log(menu(2));
}
```

```output
Soup
No item here.
```

The first position is `0`. The `if (const …)` line looks up one item. If it exists, `name` holds that item. Otherwise the `else` block gives the reply.

From a fresh checkout, start the server.

```sh
cargo build --release --locked
target/release/blasto serve examples/menu.blasto --port 3000
```

In a second terminal, try these requests.

```sh
curl -sS 'http://127.0.0.1:3000/menu?position=1'
curl -sS 'http://127.0.0.1:3000/menu?position=2'
```

The first returns `{"item":"Soup"}`. The second returns `{"item":"No item here."}`. Both positions are valid numbers. A negative position such as `-1` cannot fit in `u32`, so the server returns HTTP 400 before calling `menu`. Press Ctrl+C in the first terminal to stop the server.

## Limit a GET input

**Source preview.** The [catalog](https://github.com/blastoinc/blasto/blob/main/examples/catalog/price.blasto) accepts item numbers 1 through 3. Item 2 is free. Item 3 has no price yet. Item 0 is outside the catalog.

Build from source to try `@GET("/price", "price", item >= 1 && item <= 3)`. Released 0.5.0 supports only an upper limit.

```sh
cargo build --release --locked
target/release/blasto serve examples/catalog/price.blasto --port 3000
```

Open these paths at `http://127.0.0.1:3000`.

| Path | Result |
| --- | --- |
| `/price?item=2` | HTTP 200 with `{"price":"0"}` |
| `/price?item=3` | HTTP 200 with `{"price":"missing"}` |
| `/price?item=0` or `/price?item=4` | HTTP 400 before the lookup runs |

The local server, CGI program and Cloudflare Worker all reject out-of-range inputs with HTTP 400. Calling the [exported browser function](cli.md#choose-a-browser-function) with an out-of-range number throws `RangeError`. Calls inside Blasto use the parameter type alone. Check the range in your program too if it matters on the command line.

## Build a standalone server

Save the server as a program you can run again. The executable needs the usual system libraries on a compatible machine. It runs without Blasto, Rust or Node.js.

```sh
target/release/blasto build greeting.blasto --emit=server --release -o target/greeting
./target/greeting --port 3000
```

### Run requests in parallel

**Source preview after 0.5.0.** By default, one thread runs an event loop. While one visitor is still sending a request, the server can answer another. Once a calculation starts, that thread must finish it before starting the next one.

To let two visitors’ calculations run at the same time, build the CLI from this checkout and start the server with two workers.

```sh
cargo build --release --locked
target/release/blasto serve examples/web.blasto --port 3000 --threads 2
```

Open `http://127.0.0.1:3000/` for the same greeting. Use a whole number from 1 to 64. Omit `--threads` or pass `--threads 1` for the single event loop. With 2 or more, a separate listener sends connections to that many worker threads. Each handler still runs synchronously on one worker.

For a standalone server built with the source preview, pass the option when starting the program, as in `./target/greeting --port 3000 --threads 2`. Live hotfix trials require one server thread.

## Use Apache or Nginx

**Ticket desk example.** Five tickets cost $20. Apache or Nginx serves the [browser files](https://github.com/blastoinc/blasto/tree/main/examples/browser/public) and forwards requests for `/quote` to a standalone Blasto server on the same computer.

Stop the greeting server with Ctrl+C to free port 3000. From the repository root, build and start the price server.

```sh
target/release/blasto build examples/browser/server/quote.blasto --emit=server --release -o target/ticket-server
./target/ticket-server --port 3000
```

In another terminal, check the price directly.

```sh
curl -sS 'http://127.0.0.1:3000/quote?quantity=5'
```

```json
{"dollars":20}
```

Follow the [Apache and Nginx examples](https://github.com/blastoinc/blasto/tree/main/examples/browser/proxy) to build the browser files and connect the page to this server. The browser checks the seating locally. The server sets the price.

## Use CGI on shared hosting

A shared host can run the same ticket price route without root access or a server process you manage. With CGI, the host starts the program for one request and the program exits after sending its answer. FastCGI is unsupported.

**Source preview for forms.** The [guestbook](https://github.com/blastoinc/blasto/tree/main/examples/apps/cgi-guestbook) serves HTML and saves messages. With no `@GET` routes and a call to `formField` from `blasto:cgi`, `--emit=cgi` runs your own `main` once. Print fixed CGI headers followed by a blank line and the page. Use [HTML templates](syntax.md#html-templates) for visitor text. Your program handles the method, query, cookies and response headers. The JSON route adapter still accepts GET only.

`formField("name")` reads a field from an `application/x-www-form-urlencoded` POST. It reads exactly `CONTENT_LENGTH` bytes once per process, up to 8192 bytes. Use `??` or an `else` branch for a missing field, duplicate key, malformed escape, invalid UTF-8, NUL or incomplete body. Calls in tests stay offline.

Ask your provider whether your plan allows native CGI programs and passes `PATH_INFO` to them. A cPanel account alone does not guarantee either feature.

- Build `tickets.cgi` with `--emit=cgi` on a machine that matches the host’s operating system, processor and system libraries. Follow the [CGI walkthrough](https://github.com/blastoinc/blasto/tree/main/examples/browser/cgi).
- Upload the executable to the host’s CGI folder. Set the file permissions your provider requires to run it.
- For a host using `cgi-bin`, open `/cgi-bin/tickets.cgi/quote?quantity=5` on your site. The host passes `/quote` as `PATH_INFO`. Five tickets should return `{"dollars":20}`.

## Spot a server problem

Ask the server to tell you when a calculation takes more than half a second. A fast greeting produces no alert.

```sh
target/release/blasto serve examples/web.blasto --watch-ms 500
```

The server prints one JSON line to standard error when a handler panics, returns HTTP 500 three times in a row or takes longer than the budget. A trial panic counts even when the original function recovers. The report names the function and leaves out paths, inputs, answers and error messages. The server never contacts a model or a monitoring service.

Use a positive whole number of milliseconds. The same flag works when starting a compiled server. The timer covers only the handler. For each function, another result resets the failure count. Repeated failures generate one `repeated_500` event per streak. The `panic` and `slow` events are separate. To limit noise, each function can print up to ten reports of each kind per one-minute window. Leave off the flag to disable reports. In the source preview, caught handler errors stay out of the terminal by default, even when Rust backtraces are enabled.

[Try the alert receiver](https://github.com/blastoinc/blasto/tree/main/examples/alerts) with three sample reports. It can also accept filtered OpenTelemetry logs and custom New Relic or Datadog webhooks. It saves a private record for review. You still need a test that shows what went wrong.

## Try a fix on your computer

**Local experiment.** Use a real terminal on Linux, Node.js 22+, Rust with `wasm32-wasip1` and the current checkout. Use only trusted examples with made-up data. This is a separate local server. It cannot update an existing service.

The [tour booking example](https://github.com/blastoinc/blasto/blob/main/examples/repair/seats.blasto) counts only the three paying guests. The guide rides free but still needs a seat. To reserve all four seats, a saved reply suggests `guests + staff`. Start the experiment from the repository root.

```sh
rustup target add wasm32-wasip1
cargo build --release --locked
target/release/blasto serve examples/repair/seats.blasto --live-hotfix \
  --function seats --reply examples/repair/seats-reply.json \
  --hidden-tests examples/repair/seats.tests
```

Blasto reproduces the failure and tests the saved change on native and WebAssembly builds without calling a model. The extra test in `seats.tests` checks that four guests and two guides get six seats. This catches a shortcut like adding one seat to every group with a guide.

The terminal shows the calculation before and after. The server starts with the original, incorrect count.

1. Review the change. Type `approve` in the server terminal to try it on every twentieth valid request for `/seats`.
2. From a second Bash terminal, send twenty requests with the command below. Expect nineteen answers of `3` followed by one answer of `4`.
3. Check the answer yourself. Type `promote` in the first terminal to use the fix on all requests to this route. Run the same command again to see twenty answers of `4`.
4. Type `rollback` to return to the original three seats. Stop with Ctrl+C. Your source file stays unchanged.

```sh
for i in {1..20}; do
  curl -sS 'http://127.0.0.1:3000/seats?guests=3&staff=1'
done
```

Only the terminal can control this experiment. Promotion requires at least one successful response from the new calculation. If the new calculation panics or returns a server error, Blasto switches back to the original and retries the request there. A wrong answer can still look like a successful response. A slow calculation can still block the server. Other routes keep their original code. Keep real users, payments, authentication and permissions out of this experiment.

## Inspect routes as JSON

Run `target/release/blasto doc greeting.blasto --json`. In `functions`, find `hello` and read its `route` object. This route takes no inputs.

```json
{
  "method": "GET",
  "path": "/",
  "field": "message",
  "result": "string",
  "params": []
}
```

Ordinary functions and `main` omit `route`. The [repository example](https://github.com/blastoinc/blasto/blob/main/examples/web.blasto) includes a second route with inputs. Its [generated JSON](#inspect-routes-as-json) lists each parameter's `name` and inclusive `max`.

In the source preview, a positive minimum adds `min`. For example, `target/release/blasto doc examples/catalog/price.blasto --json` shows `{"name":"item","min":1,"max":3}` in `params`. An omitted `min` means zero.

## Route reference

```text
route = "@GET" "(" path [ "," field [ "," limits ] ] ")"
limits = lower [ "&&" upper ] | upper [ "&&" lower ]
lower = parameter ">=" decimal
upper = parameter "<=" decimal
```

- Put `///` comments above `@GET`. Place the annotation immediately before a helper that returns a value. In the [source preview](syntax.md#share-a-public-calculation), you can put `export` between the annotation and `function` to share that calculation with a browser. Keep one `main`. Serving skips `main` and the tests.
- Use a unique double-quoted path. Start with `/` and separate segments with slashes. Each segment must match `[A-Za-z0-9_-]+`. Only the root path can end in a slash.
- Accept zero or more `u8`, `u16` or `u32` parameters. Pass each name once in the query string with unsigned decimal digits. Use raw ASCII without percent encoding.
- Limit one named parameter. In the [source preview](#limit-a-get-input), use a minimum (`item >= 1`), a maximum (`item <= 3`) or both in either order with `&&`. Write each limit at most once and repeat the same parameter name. Both limits are inclusive and must fit the parameter type. The minimum cannot exceed the maximum.
- Return `u8`, `u16`, `u32` or `string`. Write the return type after `):`. The second argument to `@GET` names the response field. It defaults to `result`. For example, `@GET("/price", "cents", pct <= 100)` puts the answer in `cents` and limits `pct` to 100.

## Request failures and limits

- `400` means an input was missing, repeated, unexpected, malformed or out of range.
- `404` means no route matched the path.
- `405` means the request used a method other than GET.
- `500` means the handler failed, for example on integer overflow.

`serve` and `build --emit=server` default to `src/main.blasto`. They accept `--release` and reject `--target`. The server listens only on `127.0.0.1`. The default port is 3000. For automated checks, pass `--port 0` to `serve` or the saved executable and read the address from its startup line.

Use trusted programs locally. All threads share a limit of 64 active HTTP/1 connections. Each connection has an 8 KiB read buffer limit and closes after one response. The five-second timeout applies to network activity. A calculation can keep a worker busy past that deadline. If all workers are busy, other requests wait.
