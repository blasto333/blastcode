# Bunny Storage

**Source preview.** Your café keeps today's menu in Bunny Storage, a service from [bunny.net](https://bunny.net) for storing files online. This program saves the menu there and reads it back. The same module can also clear an old copy of a page from Bunny's delivery network.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Save a menu

You need a bunny.net account and a storage zone. A zone is a named place for files. [Create one](https://bunny.net/docs/storage/quickstart.md) first. Bunny may charge for storage and traffic.

Save this program as `menu.blasto`.

```text
import { getFile, putFile } from "blasto:bunny";

function main(): void {
    putFile("menus/today.txt", "Tea 3, Cake 5");
    console.log(getFile("menus/today.txt"));
}
```

Build it, give it the name and password of your zone, then run it. You find both on the **Access** page of the zone.

```sh
target/release/blasto build menu.blasto -o menu
export BUNNY_STORAGE_ZONE='cafe-menus'
export BUNNY_STORAGE_KEY='your-zone-password'
export BUNNY_STORAGE_REGION='ny'
./menu
```

It prints the menu.

```text
Tea 3, Cake 5
```

The first build downloads Rust packages and can take a few minutes. No AI is involved.

`BUNNY_STORAGE_REGION` is the start of the address on the same page, such as `ny` for `ny.storage.bunnycdn.com`. Leave it out if the address is plain `storage.bunnycdn.com`.

## Keep keys out of the code

Blasto never accepts a Bunny key in a `.blasto` file. Every option holds the name of an environment variable, never its value.

```text
getFile("menus/today.txt", { accessKeyEnv: "CAFE_KEY", zoneEnv: "CAFE_ZONE" })
```

The compiler rejects anything that does not look like a variable name and does not repeat it in the error. This check cannot spot every secret, so review your code before you share it.

To try a native program against a server on this computer, set `BUNNY_STORAGE_URL` or `BUNNY_API_URL` to a local address such as `http://127.0.0.1:8080`. Any other value is refused. A Worker still talks to bunny.net.

Bunny uses two kinds of key. The password of a zone works for its files. The API key of your account works for `purgeCache` and for much more, so keep it extra safe.

## Plan for a failure

A call by itself stops the program when it fails. Add a backup after `??` or read the reason in an `else` block.

```text
if (const menu = getFile("menus/today.txt")) {
    console.log(menu);
} else (const reason) {
    console.log(reason);
}
```

If there is no such file, the reason is `nothing in this storage zone has this path`.

`blasto test` never opens a connection. Every call fails with `the network is off in tests`, so you can test your backup.

## See what is in a folder

`listFiles` returns the names in one folder as JSON text. Use `""` for the top folder.

```text
import { listFiles } from "blasto:bunny";

interface Entry { name: string; type: string; }

function main(): void {
    const entries: Entry[] = JSON.parse(listFiles("menus"));
    for (const entry of entries) {
        console.log(entry.name);
    }
}
```

The text looks like `[{"name":"today.txt","type":"file"}]`. The `type` is `file` or `folder`.

## Show visitors the new menu

Bunny's delivery network keeps copies of your pages close to your visitors. After a change, some of them still see the old copy. `purgeCache` asks Bunny to drop the copies of one address. It needs the API key of your account in `BUNNY_API_KEY`.

```text
purgeCache("https://cafe-menus.b-cdn.net/menus/today.txt");
```

Take care with an address that ends in `/`. Bunny can then drop every copy that starts with it.

## Use it in a Cloudflare Worker

This route shows the menu.

```text
import { getFile } from "blasto:bunny";

@GET("/menu")
function menu(): string {
    return getFile("menus/today.txt") ?? "Ask at the counter";
}

function main(): void {
    console.log(menu());
}
```

Build the Worker.

```sh
target/release/blasto build menu.blasto --emit=worker --release -o menu-worker
```

The same calls use Cloudflare's own `fetch`. The keys, the zone and the region come from [Worker secrets](https://developers.cloudflare.com/workers/configuration/secrets/) with the same names. The [HTTP guide](http.md#use-it-in-a-cloudflare-worker) shows how to set them. They never enter the compiled Blasto program.

One visit can make up to 20 calls. Your route is public. Return only what every visitor may see, and do not save or delete files in a route.

## Function reference

| Function | Result |
| --- | --- |
| `getFile(path)` | The text of the file. It fails if there is none. |
| `putFile(path, body)` | `OK`. It replaces an older file with the same path and creates missing folders. |
| `deleteFile(path)` | `OK`. If the path is a folder, Bunny deletes everything in it. |
| `listFiles(folderPath)` | JSON text with the `name` and `type` of each entry. |
| `purgeCache(url)` | `OK`. It drops the saved copies of one web address. |

Every input is a string. Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `accessKeyEnv` | `"BUNNY_STORAGE_KEY"` | The variable with the password of the storage zone. |
| `zoneEnv` | `"BUNNY_STORAGE_ZONE"` | The variable with the name of the storage zone. |
| `regionEnv` | `"BUNNY_STORAGE_REGION"` | The variable with the region. Without it, Blasto uses the main region. If you name a variable here, it must be set. |
| `apiKeyEnv` | `"BUNNY_API_KEY"` | The variable with the API key of the account. Only `purgeCache` uses it. |

## Limits

- Files hold UTF-8 text up to 1 MiB. Images fail.
- A list can hold up to 1 MiB of names. Bunny sends more details than that for each file, so a folder with many thousands of files fails.
- A path can hold up to 1024 bytes. It cannot contain empty parts, `.`, `..` or `\`.
- `blasto:dropbox` and `blasto:gdrive` also have a `deleteFile`. Import each one in its own file.
- A call stops after 30 seconds in a program or Worker and after 4 seconds in a native server.
- Blasto never tries a failed call again. One that ran out of time may still have changed a file.

| Reason | What to check |
| --- | --- |
| `missing environment variable BUNNY_STORAGE_ZONE` | The variable is set where the program runs. |
| `bunny.net refused the key. Check the key, the zone and the region` | You use the password of the zone, not the API key, and the region matches the Access page. |
| `bunny.net refused the API key` | You use the API key of the account for `purgeCache`. |
| `environment variable NAME is not a region such as ny` | The variable holds only the start of the address. |
| `could not connect to bunny.net` | The network and the region. |

Reasons never include a path, an address or a key. Browser, CGI, assembly and non-desktop `--target` builds do not support these calls. See [where modules work](stdlib.md#where-modules-work).
