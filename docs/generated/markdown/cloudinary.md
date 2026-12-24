# blasto:cloudinary

Call Cloudinary from a Blasto program.

Example: `upload("123", "{}")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## upload

`upload(id: string, json: string): string`

Upload items on Cloudinary and return the reply as text.

Example: `upload("123", "{}")`

## getResource

`getResource(id: string, id2: string): string`

Read resource on Cloudinary and return the reply as text.

Example: `getResource("123", "abc")`

## deleteResource

`deleteResource(id: string, id2: string, json: string): string`

Delete resource on Cloudinary and return the reply as text.

Example: `deleteResource("123", "abc", "{}")`
