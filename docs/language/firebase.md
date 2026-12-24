# Firebase

**Source preview.** Your café keeps today's menu in Firebase Realtime Database. This program saves the menu and reads it back.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Save a menu

You need a Firebase database. Save this program as `menu.blasto`.

```text
import { get, set } from "blasto:firebase";

function main(): void {
    set("menus/today", `{"item":"Tea","price":3}`);
    console.log(get("menus/today"));
}
```

```sh
target/release/blasto build menu.blasto -o menu
export FIREBASE_URL='https://your-project.firebaseio.com'
export FIREBASE_TOKEN='your-database-token'
./menu
```

It prints the saved document. The first build downloads Rust packages. No AI is involved.

## Keep keys out of the code

The default variables are `FIREBASE_URL`, `FIREBASE_TOKEN` and `FIREBASE_PROJECT`. Name another variable with `endpointEnv`, `tokenEnv` or `extraEnv`.

## Where it runs

This module works in native programs, native servers and Cloudflare Workers. `blasto test` stays offline.

## Function reference

| Function | Result |
| --- | --- |
| `get(path)` | The document as JSON text. |
| `set(path, document)` | The saved document, or `OK`. |
| `remove(path)` | The reply from Firebase, or `OK`. |
