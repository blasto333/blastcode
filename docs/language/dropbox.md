# Dropbox

**Source preview.** Your café shares today's menu in a Dropbox folder. This program saves the menu there and reads it back.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Save a menu

First, [create a Dropbox app](https://www.dropbox.com/developers/apps). This gives your program its own way in.

1. Choose **App folder**, so the program can reach only one folder.
2. On the **Permissions** tab, turn on `files.content.read`, `files.content.write` and `files.metadata.read`.
3. On the **Settings** tab, generate an access token. A token is a long password for programs.

Save this program as `menu.blasto`.

```text
import { download, upload } from "blasto:dropbox";

function main(): void {
    upload("/menus/today.txt", "Tea 3, Cake 5");
    console.log(download("/menus/today.txt"));
}
```

Build it, give it the token and run it.

```sh
target/release/blasto build menu.blasto -o menu
export DROPBOX_ACCESS_TOKEN='your-token'
./menu
```

It prints the menu.

```text
Tea 3, Cake 5
```

The first build downloads Rust packages and can take several minutes. No AI is involved.

## Keep the token out of the code

Blasto never accepts a token in a `.blasto` file. It reads the token from the `DROPBOX_ACCESS_TOKEN` environment variable. To use another variable, give its name.

```text
download("/menus/today.txt", { tokenEnv: "CAFE_TOKEN" })
```

The compiler rejects anything that does not look like a variable name and does not repeat it in the error. This check cannot spot every secret, so review your code before you share it.

To try a native program against a server on this computer, set `DROPBOX_API_URL` to a local address such as `http://127.0.0.1:8080`. Any other value is refused. A Worker still talks to Dropbox.

**A Dropbox token stops working after a short time.** Blasto does not renew it. For a program that runs for days, let another tool [get a new token](https://docs.dropboxapi.com/dropbox-api/docs/oauth.md) and start the program again with it.

## Plan for a failure

A call by itself stops the program when it fails. Add a backup after `??` or read the reason in an `else` block.

```text
if (const menu = download("/menus/today.txt")) {
    console.log(menu);
} else (const reason) {
    console.log(reason);
}
```

If there is no such file, the reason is `nothing in Dropbox has this path`.

`blasto test` never opens a connection. Every call fails with `the network is off in tests`, so you can test your backup.

## See what is in a folder

`listFolder` returns everything directly inside one folder as JSON text. Use `""` for the top folder.

```text
import { listFolder } from "blasto:dropbox";

interface Entry { name: string; path: string; type: string; }

function main(): void {
    const entries: Entry[] = JSON.parse(listFolder("/menus"));
    for (const entry of entries) {
        console.log(entry.path);
    }
}
```

The text looks like `[{"name":"today.txt","path":"/menus/today.txt","type":"file"}]`. The `type` is `file` or `folder`. Dropbox sends a long list in parts, and Blasto joins them.

## Use it in a Cloudflare Worker

This route shows the menu.

```text
import { download } from "blasto:dropbox";

@GET("/menu")
function menu(): string {
    return download("/menus/today.txt") ?? "Ask at the counter";
}

function main(): void {
    console.log(menu());
}
```

Build the Worker.

```sh
target/release/blasto build menu.blasto --emit=worker --release -o menu-worker
```

A native program uses Dropbox's official Rust package. That package cannot run in a Worker, so there the same calls reach the Dropbox web service with Cloudflare's own `fetch`. The results and reasons are the same.

The token comes from a [Worker secret](https://developers.cloudflare.com/workers/configuration/secrets/) with the same name. The [HTTP guide](http.md#use-it-in-a-cloudflare-worker) shows how to set one. It never enters the compiled Blasto program.

One visit can make up to 20 calls. Your route is public. Return only what every visitor may see, and do not save or delete files in a route.

## Function reference

| Function | Result |
| --- | --- |
| `download(path)` | The text of the file. It fails if there is none. |
| `upload(path, body)` | `OK`. It replaces an older file with the same path and creates missing folders. |
| `deleteFile(path)` | `OK`. If the path is a folder, Dropbox deletes everything in it. |
| `listFolder(path)` | JSON text with the `name`, `path` and `type` of each entry. |

Every input is a string. Every function returns a `string` and accepts options in braces at the end. Start each path with `/`. With an **App folder** app, `/` is the folder of the app.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"DROPBOX_ACCESS_TOKEN"` | The variable with the access token. |

## Limits

- Files hold UTF-8 text up to 1 MiB. Images and Dropbox Paper documents fail.
- A list can hold up to 1 MiB of names and paths.
- `blasto:bunny` and `blasto:gdrive` share some of these names. Import each module in its own file.
- A call stops after 30 seconds in a program or Worker and after 4 seconds in a native server. A long list counts as one call.
- Blasto never tries a failed call again. One that ran out of time may still have changed a file.
- Blasto stays on version 0.21.0 of the `dropbox-sdk` package. It works with Rust 1.88. Requests travel through `reqwest`, the package that `blasto:http` uses, so every call has a time limit.

| Reason | What to check |
| --- | --- |
| `missing environment variable DROPBOX_ACCESS_TOKEN` | The variable is set where the program runs. |
| `Dropbox refused the token. It may have expired or lack a permission` | Turn on the permissions first, then generate a new token. |
| `use a path that starts with /, such as /menus/today.txt` | The path also has no `/` at the end. |
| `this path is a folder` | `download` needs a file. |
| `a folder or another file is in the way` | Choose another path. |
| `too many requests. Try again later` | Wait a moment before the next call. |

Reasons never include a path, a file or a token. Browser, CGI, assembly and non-desktop `--target` builds do not support these calls. See [where modules work](stdlib.md#where-modules-work).
