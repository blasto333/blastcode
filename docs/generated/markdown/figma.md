# blasto:figma

Call Figma from a Blasto program.

Example: `getFile("123")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getFile

`getFile(id: string): string`

Read file on Figma and return the reply as text.

Example: `getFile("123")`

## getFileNodes

`getFileNodes(id: string, ids: string): string`

Read file nodes on Figma and return the reply as text.

Example: `getFileNodes("123", "1,2")`

## getComments

`getComments(id: string): string`

Read comments on Figma and return the reply as text.

Example: `getComments("123")`

## postComment

`postComment(id: string, json: string): string`

Post comment on Figma and return the reply as text.

Example: `postComment("123", "{}")`
