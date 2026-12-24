# blasto:datadog

Send metrics, logs and events to Datadog.

Example: `metric("cafe.cups", "3")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## metric

`metric(name: string, value: string): string`

Send one metric value.

Example: `metric("cafe.cups", "3")`

## log

`log(message: string): string`

Send one log message.

Example: `log("menu missing")`

## event

`event(title: string, text: string): string`

Send one event with a title and text.

Example: `event("Oven", "The oven is down")`
