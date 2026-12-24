# Cloudflare

**Source preview.** Your café shows a drink of the day. Workers KV keeps small pieces of text like this on Cloudflare, each under a name called a key. This module also saves files in R2 and calls the Cloudflare API.

It works in native programs, in native servers and in [Cloudflare Workers](worker.md). A Worker is a small program that Cloudflare runs close to your visitors.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Show the drink of the day

Save this program as `drink.blasto`. It reads the drink from KV. If nothing is saved yet, it shows `Water`.

```text
import { kvGet } from "blasto:cloudflare";

@GET("/drink")
function drink(): string {
    return kvGet("drink") ?? "Water";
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
  { "binding": "KV", "id": "your-namespace-id" }
]
```

Open `/drink` and you see `Water`. Save a value under the key `drink` and the page shows that instead. No AI is involved.

Your route is public. Return only what every visitor may see. Browsers and search engines can open a GET address at any time, so do not save or remove anything important there.

## Save a file in R2

R2 stores files online. [Create a bucket](https://developers.cloudflare.com/r2/buckets/create-buckets/), which is a named place for files. Then save a menu and read it back.

```text
import { r2Get, r2Put } from "blasto:cloudflare";

function main(): void {
    r2Put("today.txt", "Tea 3, Cake 5");
    console.log(r2Get("today.txt"));
}
```

The bucket is not in the code. A Worker finds it through a binding, and a native program finds it through [variables](#use-it-in-a-native-program). For a Worker, add this to `wrangler.jsonc`.

```json
"r2_buckets": [
  { "binding": "BUCKET", "bucket_name": "cafe-menu" }
]
```

A binding gives your Worker access without a key. If you choose another name for it, give that name to the call. The name goes in the code because it is not a secret.

```text
r2Get("today.txt", { binding: "MENU_FILES" })
```

## Use it in a native program

The same calls work outside a Worker, with the same data. There, the program signs in with these variables.

| Variable | What it holds | Used by |
| --- | --- | --- |
| `CLOUDFLARE_ACCOUNT_ID` | Your [account ID](https://developers.cloudflare.com/fundamentals/account/find-account-and-zone-ids/). | R2 and KV |
| `CLOUDFLARE_R2_BUCKET` | The name of the bucket. | R2 |
| `R2_ACCESS_KEY_ID` | The ID of an [R2 key](https://developers.cloudflare.com/r2/api/tokens/). | R2 |
| `R2_SECRET_ACCESS_KEY` | The secret part of that key. | R2 |
| `CLOUDFLARE_KV_NAMESPACE_ID` | The ID of the KV namespace. | KV |
| `CLOUDFLARE_API_TOKEN` | A Cloudflare [API token](https://developers.cloudflare.com/fundamentals/api/get-started/create-token/). | KV and the API |

R2 needs its own key because native programs reach it in the same way as Amazon S3. You need only the variables for the calls you use.

Save the R2 program above as `menu.blasto`. Set its four variables, then build and run it.

```sh
target/release/blasto build menu.blasto -o menu
./menu
```

It prints the menu.

```text
Tea 3, Cake 5
```

The first build downloads Rust packages and can take several minutes.

## Call the Cloudflare API

`apiGet` asks the [Cloudflare API](https://developers.cloudflare.com/api/) a question and returns the reply as JSON text. This one lists your sites, which Cloudflare calls zones.

```text
const zones = apiGet("/zones");
```

Leave `/client/v4` out of the path. Blasto adds the rest of the address, so your token only goes to Cloudflare.

`apiPost` sends JSON text. It changes your real account, so try it with a token that can do very little. Never let a visitor choose the path or see a reply with account details.

A Worker needs the token too. For a local test, put `CLOUDFLARE_API_TOKEN=...` in a file named `.dev.vars` in the Worker folder. Keep that file out of Git. For a live Worker, run `npx wrangler secret put CLOUDFLARE_API_TOKEN` in that folder. This changes the live Worker right away.

## Keep keys out of the code

Blasto never accepts a key or token in a `.blasto` file. To use another variable, give its name.

```text
kvGet("drink", { namespaceEnv: "CAFE_KV", binding: "MENU_KV" })
```

You can set both kinds of option in the same call. A native program uses the variable and a Worker uses the binding.

The compiler rejects anything that does not look like a name and does not repeat it in the error. This check cannot spot every secret, so review your code before you share it.

## Plan for a failure

A call by itself stops the program when it fails. Add a backup after `??` or read the reason in an `else` block.

```text
if (const saved = kvGet("drink")) {
    console.log(saved);
} else (const reason) {
    console.log(reason);
}
```

For a missing key, the reason is `no value is saved for this key`.

`blasto test` never opens a connection. Every call fails with `the network is off in tests`, so you can test your backup.

## Function reference

| Function | Result |
| --- | --- |
| `r2Get(key)` | The text of the file. It fails if there is none. |
| `r2Put(key, body)` | `OK`. It replaces an older file with the same key. |
| `r2Delete(key)` | `OK`, even if there was no such file. |
| `kvGet(key)` | The saved text. It fails if there is none. |
| `kvPut(key, value)` | `OK`. It replaces any older value. |
| `kvDelete(key)` | `OK`, even if nothing was saved. |
| `apiGet(path)` | The reply as text. |
| `apiPost(path, bodyJson)` | The reply as text, or `OK` if it is empty. |

Every input is a string. Every function returns a `string` and accepts options in braces at the end. A key here is the name of a file or a value. It is not a password.

| Option | Default | Use |
| --- | --- | --- |
| `binding` | `"BUCKET"` for R2, `"KV"` for KV | The name of the binding. Workers only. |
| `bucketEnv` | `"CLOUDFLARE_R2_BUCKET"` | The variable with the bucket. R2 in native programs. |
| `namespaceEnv` | `"CLOUDFLARE_KV_NAMESPACE_ID"` | The variable with the namespace ID. KV in native programs. |
| `accountIdEnv` | `"CLOUDFLARE_ACCOUNT_ID"` | The variable with the account ID. R2 and KV in native programs. |
| `tokenEnv` | `"CLOUDFLARE_API_TOKEN"` | The variable with the token. The API everywhere, and KV in native programs. |

## Limits

- Files, values, requests and replies hold UTF-8 text up to 1 MiB. `r2Put` marks the file as plain text.
- An R2 key can hold up to 1024 bytes and a KV key up to 512 bytes. A KV key cannot be `.` or `..`.
- A KV change can take 60 seconds or more to reach every place in the world. KV also allows one write to the same key each second.
- `kvPut` keeps a value until you change or remove it. To let it run out, use `ttlSeconds` in a Worker with [`blasto:redis`](redis.md#use-it-in-a-cloudflare-worker).
- Native programs cannot open an R2 bucket with a jurisdiction, such as the European Union. A Worker binding can.
- `blasto:digitalocean` also has `apiGet` and `apiPost`. Import each module in its own file.
- A call stops after 4 seconds in a native server. In a native program, it stops after 30 seconds. API calls in a Worker do too.
- One visit to a Worker can make up to 20 calls. See [how a Worker makes calls](http.md#use-it-in-a-cloudflare-worker).
- An R2 call in a native program can try again after a short network problem. A call that ran out of time may still have changed something.

| Reason | What to check |
| --- | --- |
| `missing R2 binding NAME` | `wrangler.jsonc` lists an R2 bucket with that binding name. |
| `missing KV binding NAME` | `wrangler.jsonc` lists a KV namespace with that binding name. |
| `missing environment variable NAME` | The variable is set where the program runs. In a Worker, add it as a secret. |
| `environment variable NAME must hold an ID of 32 letters and digits` | Copy the ID again, without spaces. |
| `no value is saved for this key` | The key. In a native program, also check the namespace ID. |
| `Cloudflare refused the token` | The token is active and has no typing mistakes. |
| `this Cloudflare token may not do that` | The permissions of the token. |
| `Cloudflare refused the R2 key` | `R2_ACCESS_KEY_ID` and `R2_SECRET_ACCESS_KEY` belong together. |
| `this R2 key may not do that` | The key may use this bucket. |
| `nothing was found at this path` | The path and any ID in it. |
| `the Cloudflare call failed` | Try later. In a Worker, KV also fails when you write to one key too often. |

Reasons never include a key, a path, a value or a credential. Browser, CGI, assembly and non-desktop `--target` builds do not support these calls. See [where modules work](stdlib.md#where-modules-work).
