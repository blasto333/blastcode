# Datadog

**Source preview.** Your café wants to know how many cups it sold. This program sends one number to Datadog.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Send a count

```text
import { metric } from "blasto:datadog";

function main(): void {
    console.log(metric("cafe.cups", "3"));
}
```

```sh
target/release/blasto build cups.blasto -o cups
export DATADOG_URL='https://api.datadoghq.com'
export DATADOG_API_KEY='your-api-key'
./cups
```

The default variables are `DATADOG_URL`, `DATADOG_API_KEY` and `DATADOG_APP_KEY`. This module works in native programs, servers and Workers.

## Function reference

| Function | Result |
| --- | --- |
| `metric(name, value)` | The Datadog reply. `value` must be a number. |
| `log(message)` | `OK` or the Datadog reply. |
| `event(title, text)` | The Datadog reply. |
