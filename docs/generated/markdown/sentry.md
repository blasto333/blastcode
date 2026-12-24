# blasto:sentry

Send error reports to Sentry.

Native: yes. Workers: yes. WASI: no. Browser: no.

## capture

`capture(message: string): string`

Send one error message.

Example: `capture("menu missing")`

## event

`event(body: string): string`

Send one JSON event.

Example: `event("{\"message\":\"menu missing\"}")`
