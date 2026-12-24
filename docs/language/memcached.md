# Memcached

**Source preview.** Your café's price list takes a few seconds to put together. Do the work once, keep the answer for a minute and hand it to everyone who asks. Memcached is a server that holds text for a short time, each piece under a name called a key.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Keep a price list

You need a Memcached server. You can [install one on your computer](https://docs.memcached.org/serverguide/). Save this program as `prices.blasto`.

```text
import { get, set } from "blasto:memcached";

function main(): void {
    set("prices", "Tea 3, Cake 5", { ttlSeconds: 60 });
    console.log(get("prices"));
}
```

Build it. Then tell it where Memcached is and run it.

```sh
target/release/blasto build prices.blasto -o prices
export MEMCACHED_URL='memcache://127.0.0.1:11211'
./prices
```

It prints the list.

```text
Tea 3, Cake 5
```

`ttlSeconds` says how many seconds to keep the text. After a minute, the key is gone. Without it, Memcached keeps the text for as long as it has room.

The first build downloads Rust packages and can take a few minutes. No AI is involved.

## Plan for a missing value

**Memcached can forget anything at any time.** It clears old values when it needs room and loses everything when it restarts. Keep the real data somewhere else, such as a [database](sql.md).

A call by itself stops the program when it fails. `get` fails when nothing is saved under the key. Add a backup after `??` or read the reason in an `else` block.

```text
if (const saved = get("prices")) {
    console.log(saved);
} else (const reason) {
    console.log(reason);
}
```

For a missing key, the reason is `no value is saved for this key`.

`blasto test` never opens a connection. Every call fails with `the network is off in tests`, so you can test your backup.

## Count visits

`incr` adds one and returns the new number. A key that does not exist yet starts at `1`.

```text
const visits = incr("visits");
```

Memcached can forget a count too. Use [`blasto:redis`](redis.md#count-visits) or a database for a number you need to keep.

## Keep the address out of the code

Blasto reads the address from the `MEMCACHED_URL` environment variable. To use another variable, give its name.

```text
get("prices", { urlEnv: "CAFE_CACHE_URL" })
```

The compiler rejects an address in that spot and does not repeat it in the error.

An address looks like `memcache://127.0.0.1:11211`. If you leave out the port, Blasto uses `11211`. If your server needs a name and password, write `memcache://name:password@127.0.0.1:11211`. Use only letters and digits in both.

Some servers accept only Memcached's text commands. Add `?protocol=ascii` to the end of the address for those.

**The connection is not encrypted.** Anyone on the network between your program and the server could read it. Use a server on the same computer or a private network.

## Where it runs

Use this module in a native program or a native server. It does not run on Cloudflare Workers. It uses the Rust package `memcache`, which opens its own network connections. A Blasto program in a Worker cannot do that. The compiler stops before it builds anything.

```text
`blasto:memcached` does not support Cloudflare Workers. Use a native program or a native server
```

In a Worker, use [`blasto:redis`](redis.md#use-it-in-a-cloudflare-worker), which saves text in Workers KV.

Browser, CGI, assembly and non-desktop `--target` builds do not support these calls either. See [where modules work](stdlib.md#where-modules-work).

## Function reference

| Function | Result |
| --- | --- |
| `get(key)` | The saved text. It fails if there is none. |
| `set(key, value)` | `OK`. It replaces any older value. |
| `del(key)` | How many keys were removed, `0` or `1`. |
| `incr(key)` | The new number, such as `2`. |

Every input is a string. Every function returns a `string`, including the counts, and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `urlEnv` | `"MEMCACHED_URL"` | The variable with the address. |
| `ttlSeconds` | None | How many seconds to keep the value, as a `u32` from `1` to `2592000`. That is 30 days. For `set` only. |

## Limits

- A key can hold up to 250 bytes. It cannot contain spaces.
- A value can hold up to 1 MiB. Most servers are set to stop a little below that.
- `incr` needs a whole number. It fails if the key holds other text.
- `blasto:http` and `blasto:redis` also have a `get`. Import each one in its own file.
- A call stops after 30 seconds in a native program and after 4 seconds in a native server.
- Blasto never tries a failed call again. One that ran out of time may still have changed the value.

| Reason | What to check |
| --- | --- |
| `missing environment variable NAME` | The variable is set where the program runs. |
| `environment variable NAME must look like memcache://127.0.0.1:11211` | The start of the address and anything after the port. |
| `could not connect to the cache or sign in` | Memcached is running. The address, user name and password are right. |
| `the value is too large for this cache` | Save less text or raise the limit on the server. |
| `the saved value is not a whole number` | Remove the key or count under another one. |

Reasons never include the address, a key or a value.
