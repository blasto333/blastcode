# blasto:pagerduty

Open, acknowledge and resolve PagerDuty alerts.

Example: `trigger("oven down")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## trigger

`trigger(summary: string): string`

Open an alert with a short summary.

Example: `trigger("oven down")`

## resolve

`resolve(dedupKey: string): string`

Resolve an alert with its dedup key.

Example: `resolve("oven-1")`

## acknowledge

`acknowledge(dedupKey: string): string`

Acknowledge an alert with its dedup key.

Example: `acknowledge("oven-1")`
