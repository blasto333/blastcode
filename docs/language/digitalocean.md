# DigitalOcean

**Source preview.** Your café keeps today's menu in DigitalOcean Spaces, a service that stores files online. This program saves the menu there and reads it back. The same module can also ask the DigitalOcean API about your account, such as which servers you have.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Save a menu

You need a DigitalOcean account and a Spaces bucket. A bucket is a named place for files. [Create one](https://docs.digitalocean.com/products/spaces/how-to/create/) first, then use its name instead of `cafe-menu`. DigitalOcean charges for Spaces.

Save this program as `menu.blasto`.

```text
import { spacesGet, spacesPut } from "blasto:digitalocean";

function main(): void {
    spacesPut("cafe-menu", "today.txt", "Tea 3, Cake 5");
    console.log(spacesGet("cafe-menu", "today.txt"));
}
```

Build it. Then tell it which region your bucket is in and run it. A region is the place you picked for the bucket, such as `nyc3`. The program also needs [your Spaces key](#keep-keys-out-of-the-code).

```sh
target/release/blasto build menu.blasto -o menu
export DO_SPACES_REGION='nyc3'
./menu
```

It prints the menu.

```text
Tea 3, Cake 5
```

The first build downloads Rust packages and can take several minutes. No AI is involved.

## Keep keys out of the code

Blasto never accepts a DigitalOcean key or token in a `.blasto` file. The program reads them from these variables when it runs.

| Variable | What it holds | Used by |
| --- | --- | --- |
| `DO_SPACES_KEY` | The ID of a [Spaces access key](https://docs.digitalocean.com/products/spaces/how-to/manage-access/). | Spaces |
| `DO_SPACES_SECRET` | The secret part of that key. | Spaces |
| `DO_SPACES_REGION` | The region of the bucket, such as `nyc3`. | Spaces |
| `DIGITALOCEAN_TOKEN` | A [personal access token](https://docs.digitalocean.com/reference/api/create-personal-access-token/). | The API |

A Spaces key and an API token are two different things. You need only the ones your program uses. Give each one access to as little as you can, such as one bucket.

To read the region or the token from another variable, give its name.

```text
spacesGet("cafe-menu", "today.txt", { regionEnv: "CAFE_REGION" })
apiGet("/v2/droplets", { tokenEnv: "CAFE_TOKEN" })
```

The compiler rejects anything that does not look like a variable name and does not repeat it in the error. It also rejects the ID of a Spaces key in that spot. This check cannot spot every secret, so review your code before you share it.

To try a native program against a server on this computer, set `DO_API_URL` or `DO_SPACES_ENDPOINT` to a local address such as `http://127.0.0.1:8080`. Any other value is refused. Production still uses `https://api.digitalocean.com` and the Spaces address for the region.

## Plan for a failure

A call by itself stops the program when it fails. Add a backup after `??` or read the reason in an `else` block.

```text
if (const menu = spacesGet("cafe-menu", "today.txt")) {
    console.log(menu);
} else (const reason) {
    console.log(reason);
}
```

If there is no such file, the reason is `no object is saved under this key`.

`blasto test` never opens a connection. Every call fails with `the network is off in tests`, so you can test your backup.

## Ask the DigitalOcean API

DigitalOcean calls its servers Droplets. `apiGet` asks the [DigitalOcean API](https://docs.digitalocean.com/reference/api/) for them and returns the reply as JSON text.

```text
const servers = apiGet("/v2/droplets");
```

Start the path with `/v2/`. Blasto adds the rest of the address, so your token only goes to DigitalOcean.

`apiPost` sends JSON text and `apiDelete` removes something. This makes a tag and removes it again.

```text
apiPost("/v2/tags", "{\"name\":\"cafe\"}");
apiDelete("/v2/tags/cafe");
```

These calls change your real account. Some create things that cost money, and a deleted Droplet does not come back. Never let a visitor choose the path.

## Where it runs

Use this module in a native program or a native server. It does not run on Cloudflare Workers. The Rust package that talks to Spaces opens its own secure connections, and a Blasto program in a Worker cannot do that. The compiler stops before it builds anything.

```text
`blasto:digitalocean` does not support Cloudflare Workers. Use a native program or a native server
```

A Worker can still call the DigitalOcean API with [`blasto:http`](http.md#use-it-in-a-cloudflare-worker).

```text
get("https://api.digitalocean.com/v2/droplets", { bearerEnv: "DIGITALOCEAN_TOKEN" })
```

To keep files next to a Worker, use R2 with [`blasto:cloudflare`](cloudflare.md).

Browser, CGI, assembly and non-desktop `--target` builds do not support these calls either. See [where modules work](stdlib.md#where-modules-work).

## Function reference

| Function | Result |
| --- | --- |
| `spacesGet(bucket, key)` | The text of the file. It fails if there is none. |
| `spacesPut(bucket, key, body)` | `OK`. It replaces an older file with the same key. |
| `spacesDelete(bucket, key)` | `OK`, even if there was no such file. |
| `apiGet(path)` | The reply as text. |
| `apiPost(path, bodyJson)` | The reply as text, or `OK` if it is empty. |
| `apiDelete(path)` | The reply as text, or `OK` if it is empty. |

Every input is a string. Every function returns a `string` and accepts options in braces at the end. In Spaces, a key is also the name of a file inside a bucket. That kind of key is not a password.

| Option | Default | Use |
| --- | --- | --- |
| `regionEnv` | `"DO_SPACES_REGION"` | The variable with the region. For Spaces only. |
| `tokenEnv` | `"DIGITALOCEAN_TOKEN"` | The variable with the API token. For the API only. |

## Limits

- Files, requests and replies hold UTF-8 text up to 1 MiB. `spacesPut` marks the file as plain text and keeps it private.
- A long list from the API comes in pages. Add `?page=2` to the path to read the next one.
- The body for `apiPost` must be JSON that starts with `{` or `[`.
- `blasto:cloudflare` also has `apiGet` and `apiPost`. Import each module in its own file.
- A call stops after 30 seconds in a native program and after 4 seconds in a native server.
- A Spaces call can try again after a short network problem. Blasto never repeats an API call. A call that ran out of time may still have changed something.

| Reason | What to check |
| --- | --- |
| `missing environment variable NAME` | The variable is set where the program runs. |
| `environment variable NAME must hold a region such as nyc3` | Use only the short name of the region. |
| `DigitalOcean refused the Spaces key` | `DO_SPACES_KEY` and `DO_SPACES_SECRET` belong together. |
| `this Spaces key may not do that` | The key may use this bucket. |
| `no bucket has this name in this region` | The name of the bucket and `DO_SPACES_REGION`. |
| `DigitalOcean refused the token` | The token is active and has no typing mistakes. |
| `this DigitalOcean token may not do that` | The scopes of the token. |
| `nothing was found at this path` | The path and any ID in it. |
| `DigitalOcean could not use the values in this request` | The JSON you sent. |
| `could not connect to DigitalOcean` | The network, and the spelling of the region. |

Reasons never include a key, a path, a value or a credential.
