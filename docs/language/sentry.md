# Sentry

**Source preview.** When the menu is missing, the café can tell Sentry. This program sends one message.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Report a problem

```text
import { capture } from "blasto:sentry";

function main(): void {
    console.log(capture("menu missing"));
}
```

```sh
target/release/blasto build alert.blasto -o alert
export SENTRY_URL='https://sentry.io'
export SENTRY_TOKEN='your-token'
./alert
```

The default variables are `SENTRY_URL`, `SENTRY_TOKEN` and `SENTRY_DSN`. This module works in native programs, servers and Workers.

## Function reference

| Function | Result |
| --- | --- |
| `capture(message)` | The Sentry reply. |
| `event(body)` | The Sentry reply. `body` is a JSON object. |
