# blasto:digitalocean

Save files in Spaces and call the DigitalOcean API.

Example: `spacesGet("cafe", "menu.txt")`

Native: yes. Workers: no. WASI: no. Browser: no.

## spacesGet

`spacesGet(bucket: string, key: string): string`

Read a text file from Spaces. Fail if there is none.

Example: `spacesGet("cafe", "menu.txt")`

## spacesPut

`spacesPut(bucket: string, key: string, body: string): string`

Save text in Spaces. Replace an older file with the same key.

Example: `spacesPut("cafe", "menu.txt", "Tea")`

## spacesDelete

`spacesDelete(bucket: string, key: string): string`

Delete a Spaces object. Succeed even if it was already gone.

Example: `spacesDelete("cafe", "menu.txt")`

## apiGet

`apiGet(path: string): string`

Call the DigitalOcean API with GET and return the reply as text.

Example: `apiGet("/v2/account")`

## apiPost

`apiPost(path: string, bodyJson: string): string`

Call the DigitalOcean API with POST. Return OK if the reply is empty.

Example: `apiPost("/v2/tags", "{\"name\":\"cafe\"}")`

## apiDelete

`apiDelete(path: string): string`

Call the DigitalOcean API with DELETE. Return OK if the reply is empty.

Example: `apiDelete("/v2/tags/cafe")`
