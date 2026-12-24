# Redis

**Source preview.** Your café shows a drink of the day. Save it once, and every program that needs it can read it in an instant. Redis keeps small pieces of text like this, each under a name called a key.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Save the drink of the day

You need a Redis server. You can [install one on your computer](https://redis.io/docs/latest/operate/oss_and_stack/install/). Save this program as `drink.blasto`.

```text
import { get, set } from "blasto:redis";

function main(): void {
    set("drink", "Mint tea");
    console.log(get("drink"));
}
```

Build it. Then tell it where Redis is and run it.

```sh
target/release/blasto build drink.blasto -o drink
export REDIS_URL='redis://127.0.0.1:6379'
./drink
```

It prints the drink.

```text
Mint tea
```

The first build downloads Rust packages and can take a few minutes. No AI is involved.

## Let a value run out

The drink changes every day, so yesterday's answer should not stay. Give `ttlSeconds` to say how many seconds to keep it. TTL is short for "time to live".

```text
set("drink", "Mint tea", { ttlSeconds: 3600 });
```

After an hour, the key is gone. Without `ttlSeconds`, Redis keeps the value until you change or remove it. Only `set` accepts this option.

## Count visits

`incr` adds one and returns the new number. A key that does not exist yet starts at `1`.

```text
const visits = incr("visits");
```

Two programs can count at the same moment and neither visit is lost. This works in native programs and servers. It does not work in a Cloudflare Worker.

## Plan for a missing value

A call by itself stops the program when it fails. `get` fails when nothing is saved under the key. Add a backup after `??` or read the reason in an `else` block.

```text
const drink = get("drink") ?? "Water";

if (const saved = get("drink")) {
    console.log(saved);
} else (const reason) {
    console.log(reason);
}
```

For a missing key, the reason is `no value is saved for this key`.

`blasto test` never opens a connection. Every call fails with `the network is off in tests`, so you can test your backup.

## Keep the address out of the code

A Redis address often holds a password. Blasto reads it from the `REDIS_URL` environment variable. To use another variable, give its name.

```text
get("drink", { urlEnv: "CAFE_REDIS_URL" })
```

The compiler rejects an address in that spot and does not repeat it in the error. Start the address with `rediss://`, with two letters s, to use a secure connection. Use it whenever Redis runs on another computer.

## Use it in a Cloudflare Worker

**A Worker uses Workers KV, not Redis.** KV is Cloudflare's own store for keys and text. The Rust package that talks to Redis cannot run in a Worker, so the same calls read and change KV there. The two do not share data.

This route shows the drink.

```text
import { get } from "blasto:redis";

@GET("/drink")
function drink(): string {
    return get("drink") ?? "Water";
}

function main(): void {
    console.log(drink());
}
```

Build the Worker.

```sh
target/release/blasto build drink.blasto --emit=worker --release -o drink-worker
```

Then add your KV namespace to `wrangler.jsonc` in the `drink-worker` folder. A namespace is one named store. Cloudflare explains how to [create a namespace](https://developers.cloudflare.com/kv/get-started/) and find its ID.

```json
"kv_namespaces": [
  { "binding": "CACHE", "id": "your-namespace-id" }
]
```

If you choose another binding name, such as `KV`, give it to the call. The name goes in the code because it is not a secret.

```text
get("drink", { binding: "KV" })
```

You can set `urlEnv` and `binding` in the same call. A native program uses the first and a Worker uses the second.

KV behaves differently from Redis in a few ways.

- `incr` always fails in a Worker. KV cannot add one safely, because two visits at the same moment could save the same number. With `incr("visits") ?? "0"`, a Worker always uses the backup.
- A change can take 60 seconds or more to reach every place in the world. Until then, some visitors see the old value or no value.
- `ttlSeconds` must be `60` or more.
- KV allows one write to the same key each second. A faster one can fail.

One visit can make up to 20 calls. See [how a Worker makes calls](http.md#use-it-in-a-cloudflare-worker).

Your route is public. Return only what every visitor may see. Browsers and search engines can open a GET address at any time, so do not save or remove anything important there.

## Function reference

| Function | Result |
| --- | --- |
| `get(key)` | The saved text. It fails if there is none. |
| `set(key, value)` | `OK`. It replaces any older value. |
| `del(key)` | How many keys were removed, `0` or `1`. |
| `exists(key)` | `1` if the key has a value and `0` if not. |
| `incr(key)` | The new number, such as `2`. Native programs and servers only. |

Every input is a string. Every function returns a `string`, including the counts, and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `urlEnv` | `"REDIS_URL"` | The variable with the address. Native programs only. |
| `binding` | `"CACHE"` | The name of the KV binding. Workers only. |
| `ttlSeconds` | None | How many seconds to keep the value, as a `u32`. For `set` only. |

## Limits

- A key can hold up to 512 bytes and a value up to 1 MiB.
- Values are text. `get` cannot read a Redis list, set or hash.
- `incr` needs a whole number. It fails if the key holds other text.
- `blasto:http` and `blasto:memcached` also have a `get`. Import each one in its own file.
- A call stops after 30 seconds in a native program and after 4 seconds in a native server.
- Blasto never tries a failed call again. One that ran out of time may still have changed the value.

| Reason | What to check |
| --- | --- |
| `missing environment variable NAME` | The variable is set where the program runs. |
| `environment variable NAME must start with redis:// or rediss://` | The start of the address. |
| `missing KV binding NAME` | `wrangler.jsonc` lists a KV namespace with that binding name. |
| `could not connect to the cache` | Redis is running and the address is right. |
| `the cache refused the user name or password` | The user name and password in the address. |
| `the key holds a list or another kind of value` | Another program uses this key. Choose a new one. |
| `the saved value is not a whole number or is too large to count` | Remove the key or count under another one. |
| `the cache rejected the request with code ...` | Look up the code in the Redis guide. KV gives no code. |

Reasons never include the address, a key or a value. Browser, CGI, assembly and non-desktop `--target` builds do not support these calls. See [where modules work](stdlib.md#where-modules-work).
