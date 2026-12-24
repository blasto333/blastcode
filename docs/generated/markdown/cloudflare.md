# blasto:cloudflare

Save files in R2, save text in Workers KV and call the Cloudflare API.

Example: `r2Get("menu.txt")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## r2Get

`r2Get(key: string): string`

Read a text file from R2. Fail if there is none.

Example: `r2Get("menu.txt")`

## r2Put

`r2Put(key: string, body: string): string`

Save text in R2. Replace an older file with the same key.

Example: `r2Put("menu.txt", "Tea")`

## r2Delete

`r2Delete(key: string): string`

Delete an R2 object. Succeed even if it was already gone.

Example: `r2Delete("menu.txt")`

## kvGet

`kvGet(key: string): string`

Read text from Workers KV. Fail if there is none.

Example: `kvGet("drink")`

## kvPut

`kvPut(key: string, value: string): string`

Save text in Workers KV. Replace any older value.

Example: `kvPut("drink", "Mint tea")`

## kvDelete

`kvDelete(key: string): string`

Delete a KV key. Succeed even if nothing was saved.

Example: `kvDelete("drink")`

## apiGet

`apiGet(path: string): string`

Call the Cloudflare API with GET and return the reply as text.

Example: `apiGet("/client/v4/user")`

## apiPost

`apiPost(path: string, bodyJson: string): string`

Call the Cloudflare API with POST. Return OK if the reply is empty.

Example: `apiPost("/client/v4/accounts", "{}")`
