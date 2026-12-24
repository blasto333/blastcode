# blasto:sentry

Send error reports to Sentry.

Example: `capture("menu missing")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## capture

`capture(message: string): string`

Send one error message.

Example: `capture("menu missing")`

## event

`event(body: string): string`

Send one JSON event.

Example: `event("{\"message\":\"menu missing\"}")`
