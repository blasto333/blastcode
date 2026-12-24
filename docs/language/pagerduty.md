# PagerDuty

**Source preview.** If the oven is down, someone needs to know. This program opens a PagerDuty incident.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Open an incident

```text
import { trigger } from "blasto:pagerduty";

function main(): void {
    console.log(trigger("oven down"));
}
```

```sh
target/release/blasto build alert.blasto -o alert
export PAGERDUTY_URL='https://events.pagerduty.com'
export PAGERDUTY_TOKEN='your-token'
export PAGERDUTY_ROUTING_KEY='your-routing-key'
./alert
```

The default variables are `PAGERDUTY_URL`, `PAGERDUTY_TOKEN` and `PAGERDUTY_ROUTING_KEY`. This module works in native programs, servers and Workers.

## Function reference

| Function | Result |
| --- | --- |
| `trigger(summary)` | The PagerDuty reply. |
| `resolve(dedupKey)` | The PagerDuty reply. |
| `acknowledge(dedupKey)` | The PagerDuty reply. |
