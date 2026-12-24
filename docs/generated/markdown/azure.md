# blasto:azure

Save files, send messages and read secrets on Azure.

Example: `blobGet("cafe", "menu.txt")`

Native: yes. Workers: no. WASI: no. Browser: no.

## blobGet

`blobGet(container: string, blob: string): string`

Read a text blob. Fail if there is none.

Example: `blobGet("cafe", "menu.txt")`

## blobPut

`blobPut(container: string, blob: string, body: string): string`

Save a text blob. Replace an older file with the same name.

Example: `blobPut("cafe", "menu.txt", "Tea")`

## blobDelete

`blobDelete(container: string, blob: string): string`

Delete a blob. Fail if there is none.

Example: `blobDelete("cafe", "menu.txt")`

## queueSend

`queueSend(queue: string, message: string): string`

Send a queue message and return its ID.

Example: `queueSend("orders", "Tea")`

## getSecret

`getSecret(secretName: string): string`

Read the current value of a Key Vault secret.

Example: `getSecret("menu-token")`
