# blasto:apns

Call Apple Push Notification service from a Blasto program.

Example: `send("123", "{}")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## send

`send(id: string, json: string): string`

Send items on Apple Push Notification service and return the reply as text.

Example: `send("123", "{}")`
