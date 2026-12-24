# blasto:gdocs

Create a menu document and read its text back.

Example: `getDocument("doc-1")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getDocument

`getDocument(id: string): string`

Read a document by ID.

Example: `getDocument("doc-1")`

## createDocument

`createDocument(json: string): string`

Create a document from JSON.

Example: `createDocument("{\"title\":\"Menu\"}")`

## updateDocument

`updateDocument(id: string, json: string): string`

Update a document from JSON.

Example: `updateDocument("doc-1", "{\"title\":\"Menu\"}")`
