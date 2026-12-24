# Google Drive

**Source preview.** Your café keeps its menus in Google Drive. This program saves a new menu there and reads it back.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Save a menu

Save this program as `menu.blasto`.

```text
import { download, upload } from "blasto:gdrive";

function main(): void {
    const id = upload("today.txt", "Tea 3, Cake 5");
    console.log(download(id));
}
```

Google Drive finds a file by its ID, not by its name. `upload` returns the ID of the new file, and `download` uses it.

You need an access token, which is a password that works for a short time. For a first try, get one from Google's [OAuth Playground](https://developers.google.com/oauthplayground/). Choose the scope `https://www.googleapis.com/auth/drive.file`. A scope says what a token may do. This one reaches only files made with the same app.

```sh
target/release/blasto build menu.blasto -o menu
export GOOGLE_DRIVE_ACCESS_TOKEN='your-token'
./menu
```

It prints the menu.

```text
Tea 3, Cake 5
```

The first build downloads Rust packages and can take several minutes. No AI is involved.

Run it again and you get a second file named `today.txt`. Drive allows many files with one name, so `upload` never replaces a file.

## Sign in without a key in the code

Blasto never accepts a token or a key in a `.blasto` file. A program looks for its sign-in in this order.

1. **The variable you name.** With `{ tokenEnv: "CAFE_TOKEN" }`, the call uses only that variable. It fails if the variable is not set.
2. **`GOOGLE_DRIVE_ACCESS_TOKEN`.** Blasto reads this one when you name no other.
3. **Your Google sign-in.** If that variable is not set either, a native program uses [Application Default Credentials](https://cloud.google.com/docs/authentication/application-default-credentials). That is Google's own way to find a sign-in on a computer. A Worker cannot do this step.

```text
download(id, { tokenEnv: "CAFE_TOKEN" })
```

An access token stops working after a short time and Blasto does not renew it. The third choice renews itself, so use it for a program that runs for days. Google's own library does the work. The sign-in must allow Google Drive.

- **A service account.** This is a Google account for a program. Put the path of its key file in `GOOGLE_APPLICATION_CREDENTIALS`. Then share a Drive folder with the email address of the account. It sees only what you share with it.
- **Your own account.** Google asks for an OAuth client ID before `gcloud` may reach Drive. See the `--client-id-file` and `--scopes` options of [`gcloud auth application-default login`](https://cloud.google.com/sdk/gcloud/reference/auth/application-default/login).

Turn on the Google Drive API in your Google Cloud project for both.

The compiler rejects anything in `tokenEnv` that does not look like a variable name and does not repeat it in the error. This check cannot spot every secret, so review your code before you share it.

To try a native program against a server on this computer, set `GOOGLE_DRIVE_API_URL` to a local address such as `http://127.0.0.1:8080`. Any other value is refused. A Worker still talks to Google Drive.

## Plan for a failure

A call by itself stops the program when it fails. Add a backup after `??` or read the reason in an `else` block.

```text
if (const menu = download("your-file-id")) {
    console.log(menu);
} else (const reason) {
    console.log(reason);
}
```

If the ID is wrong or the account may not see the file, the reason is `no file that this account can see has this ID`.

`blasto test` never opens a connection. Every call fails with `the network is off in tests`, so you can test your backup.

## Find a file

`listFiles` takes a search in [Google's own form](https://developers.google.com/workspace/drive/api/guides/search-files) and returns JSON text.

```text
import { listFiles } from "blasto:gdrive";

interface Found { id: string; name: string; mimeType: string; }

function main(): void {
    const files: Found[] = JSON.parse(listFiles("name = 'today.txt' and trashed = false"));
    for (const file of files) {
        console.log(file.id);
    }
}
```

The text looks like `[{"id":"1aBcD","name":"today.txt","mimeType":"text/plain"}]`. The `mimeType` is the kind of file.

- Use `""` to list every file outside the trash.
- A search of your own can also find files in the trash. Add `and trashed = false` to skip them.
- Do not build a search from text a visitor typed. They could change what it finds.
- Google sends a long list in parts, and Blasto joins them.

## Use it in a Cloudflare Worker

This route shows the menu. Replace the ID with your own.

```text
import { download } from "blasto:gdrive";

@GET("/menu")
function menu(): string {
    return download("your-file-id") ?? "Ask at the counter";
}

function main(): void {
    console.log(menu());
}
```

Build the Worker.

```sh
target/release/blasto build menu.blasto --emit=worker --release -o menu-worker
```

The same calls use Cloudflare's own `fetch`. The token comes from a [Worker secret](https://developers.cloudflare.com/workers/configuration/secrets/) named `GOOGLE_DRIVE_ACCESS_TOKEN`, or the name you give in `tokenEnv`. The [HTTP guide](http.md#use-it-in-a-cloudflare-worker) shows how to set one. It never enters the compiled Blasto program.

A Worker needs a token and cannot use your Google sign-in. When the token runs out, calls fail until you save a new one. For a site that must stay up, call Drive from a native server instead.

One visit can make up to 20 calls. Your route is public. Return only what every visitor may see, and do not save or delete files in a route.

## Function reference

| Function | Result |
| --- | --- |
| `download(fileId)` | The text of the file. |
| `upload(name, body)` | The ID of a new text file in the top folder of the account. |
| `deleteFile(fileId)` | `OK`. |
| `listFiles(query)` | JSON text with the `id`, `name` and `mimeType` of each file. |

**`deleteFile` is permanent.** It skips the trash, so nobody can bring the file back. The ID of a folder deletes the files in it too.

Every input is a string. Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"GOOGLE_DRIVE_ACCESS_TOKEN"` | The variable with the access token. |

## Limits

- Files hold UTF-8 text up to 1 MiB. Images fail.
- Google Docs, Sheets and Slides have no text file inside, so `download` cannot read them.
- A list can hold up to 1 MiB of names. A search can hold up to 4096 bytes.
- `blasto:bunny` and `blasto:dropbox` share some of these names. Import each module in its own file.
- A call stops after 30 seconds in a program or Worker and after 4 seconds in a native server. Finding your sign-in and joining a long list count too.
- Blasto never tries a failed call again. One that ran out of time may still have saved or deleted a file.

| Reason | What to check |
| --- | --- |
| `set GOOGLE_DRIVE_ACCESS_TOKEN or sign in with a Google account for Drive` | There is no token, and Blasto found no Google sign-in that allows Drive. |
| `missing environment variable NAME` | The variable is set where the program runs. |
| `Google refused the token. It may have expired` | Get a new token. |
| `this Google account or token may not do that` | The scope of the token, the sharing of the file, and that the Google Drive API is on. |
| `use a file ID from Google Drive, not a name or a web address` | In a link to a file, the ID is the long part after `/d/`. |
| `Google Drive could not read this search` | The quotes and words in the search. |

Reasons never include a name, a file, an ID or a token. Browser, CGI, assembly and non-desktop `--target` builds do not support these calls. See [where modules work](stdlib.md#where-modules-work).
