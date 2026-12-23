# HTTP requests

**Source preview.** Your café keeps its menu on a small web server. This program asks for the menu and prints it.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Read a menu

First, make a menu and share it on your own computer. This needs [Python 3](https://www.python.org/downloads/).

```sh
mkdir cafe
echo 'Tea $3' > cafe/menu.txt
python3 -m http.server 8000 --bind 127.0.0.1 --directory cafe
```

Leave that running. Save this program as `menu.blasto` and open a second terminal.

```text
import { get } from "blasto:http";

function main(): void {
    const menu = get("http://127.0.0.1:8000/menu.txt");
    console.log(menu.trim());
}
```

It prints the menu.

```text
Tea $3
```

Build it once, then run it.

```sh
target/release/blasto build menu.blasto -o menu
./menu
```

The first build downloads Rust packages and can take a few minutes. `get` sends the request, waits for the reply and returns it as a `string`. No AI is involved.

## Plan for a closed kitchen

Stop the Python server with Ctrl+C and run `./menu` again. The program stops and tells you why.

```text
blasto:http: could not connect in main at line 4, column 18
```

To keep going, give a backup after `??`.

```text
const menu = get("http://127.0.0.1:8000/menu.txt") ?? "Ask at the counter";
```

To use the reason, add an `else` block.

```text
if (const menu = get("http://127.0.0.1:8000/menu.txt")) {
    console.log(menu);
} else (const reason) {
    console.log(reason);
}
```

A reply with a status outside 200 to 299 is a failure too. A missing page gives the reason `HTTP 404`.

## Send an order

`post` sends text to a service. Use `JSON.stringify` to turn an object into JSON.

```text
import { post } from "blasto:http";

interface Order {
    item: string;
    count: u32;
}

function main(): void {
    const order: Order = { item: "Tea", count: 2 };
    const reply = post("https://example.com/orders", JSON.stringify(order));
    console.log(reply);
}
```

Replace the address with your own service. To ignore the reply, write `post(url, body);` on its own line in a `void` function. A failure still stops the program.

## Use a key

Many services ask for a key. Keep it in an environment variable and give Blasto the name of that variable.

```text
const orders = get("https://example.com/orders", { bearerEnv: "CAFE_TOKEN" });
```

Set `CAFE_TOKEN` on the computer that runs the program. The program sends its value as `Authorization: Bearer ...`. For a service with its own header, use `headersEnv`.

```text
const orders = get("https://example.com/orders", {
    headersEnv: { "X-Api-Key": "CAFE_KEY" },
});
```

- The variable name must be in quotes. Use capital letters, digits and `_`.
- The compiler rejects headers such as `Authorization`, `Cookie` and `X-Api-Key` in plain `headers`.
- A request with a key needs an `https://` address. Your own computer is the one exception, for local tests.
- Never put a key in the address or the body. The compiler cannot spot it there.
- If the variable is missing, the call fails with `missing environment variable CAFE_TOKEN`. It sends nothing.
- `blasto run` and `blasto serve` remove some well-known keys before they start your program. These include `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY`, `GH_TOKEN` and `GITHUB_TOKEN`. Pick your own name, such as `CAFE_TOKEN`, or build the program and start it yourself.

## Use it in a web server

A `@GET` route can call a service and return the answer.

```text
import { get } from "blasto:http";

@GET("/menu")
function menu(): string {
    return get("https://example.com/menu", { bearerEnv: "CAFE_TOKEN" }) ?? "closed";
}

function main(): void {
    console.log(menu());
}
```

A call without a backup answers `500` when it fails. The reason stays out of the reply.

Each call holds one server thread while it waits. Start the server with `--threads 4` to help other visitors in the meantime. A call in a server stops after 4 seconds.

Your route is public. Anyone who opens `/menu` makes the server use your key. Return only what every visitor may see.

## Use it in a Cloudflare Worker

Build the same file as a Worker.

```sh
target/release/blasto build menu.blasto --emit=worker --release -o menu-worker
```

The Worker sends requests with Cloudflare's own `fetch`. Keys come from [Worker secrets](https://developers.cloudflare.com/workers/configuration/secrets/). For a local test, put `CAFE_TOKEN=...` in a file named `.dev.vars` in the `menu-worker` folder. Keep that file out of Git. For a live Worker, run `npx wrangler secret put CAFE_TOKEN` in that folder. This changes the live Worker right away.

The key never enters the compiled Blasto program. The Worker adds it as the request leaves.

A Blasto program in a Worker cannot pause. For each call, the Worker makes the request and starts your function again with the reply. Earlier replies are saved, so each request goes out once. One visit can make up to 20 calls. Long calculations before a call run again, so make calls first.

## Function reference

| Function | Request |
| --- | --- |
| `get(url)` | GET |
| `post(url, body)` | POST |
| `put(url, body)` | PUT |
| `patch(url, body)` | PATCH |
| `del(url)` | DELETE. JavaScript reserves the word `delete`. |
| `request("HEAD", url, "")` | The method you name in quotes. Choose GET, POST, PUT, PATCH, DELETE, HEAD or OPTIONS. |

`url` and `body` are strings. Every function returns the body of the reply as a `string`. Each accepts options in braces at the end.

| Option | Example | Use |
| --- | --- | --- |
| `headers` | `{ Accept: "text/plain" }` | Plain headers. Put a name with a dash in quotes. |
| `bearerEnv` | `"CAFE_TOKEN"` | The variable that holds a bearer token. |
| `headersEnv` | `{ "X-Api-Key": "CAFE_KEY" }` | Headers with values from variables. |

## Limits

- Start the address with `https://` or `http://`. Encode spaces and accents first. Leave out user names and passwords.
- Do not let a visitor choose the address. They could reach private services on your network. Blasto does not block those addresses.
- Requests and replies can hold up to 1 MiB of UTF-8 text. Files such as images fail.
- A call stops after 30 seconds in a program or Worker and after 4 seconds in a server.
- Blasto does not follow a redirect, since that could send your key to another site. It fails with a reason such as `HTTP 301`. Use the final address.
- A request with a body is sent as `application/json`. Set `"Content-Type"` in `headers` to change that.
- Blasto never tries a failed call again. A call that timed out may still have reached the service. Check before you send an order twice.
- The program cannot read the headers or the status of a successful reply.

| Reason | What to check |
| --- | --- |
| `HTTP 401` or `HTTP 403` | The key and what it may do. |
| `HTTP 404` | The address. |
| `could not connect` | The service is running and the site name is right. |
| `request timed out` | The service is slow. Try later. |
| `request failed` | The connection broke. A Worker also uses this when it cannot connect. |
| `missing environment variable NAME` | The variable is set where the program runs. |
| `the reply exceeds 1 MiB` | Ask the service for less at a time. |
| `the reply is not UTF-8 text` | The address returns text. |

Browser, CGI, assembly and `--target` builds do not support these calls. See [where modules work](stdlib.md#where-modules-work).
