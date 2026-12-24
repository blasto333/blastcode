# blasto:mongodb

Read and change documents in MongoDB.

Example: `find("drinks")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## find

`find(collection: string, filter?: string): string`

Return every matching document as a JSON list.

Example: `find("drinks")`

## findOne

`findOne(collection: string, filter?: string): string`

Return the first matching document as JSON. Fail if there is none.

Example: `findOne("drinks", "{\"name\":\"Tea\"}")`

## insertOne

`insertOne(collection: string, document: string): string`

Insert one document and return its ID.

Example: `insertOne("drinks", "{\"name\":\"Tea\"}")`

## updateOne

`updateOne(collection: string, filter: string, update: string): string`

Update the first match and return how many documents changed.

Example: `updateOne("drinks", "{\"name\":\"Tea\"}", "{\"$set\":{\"price\":3}}")`

## deleteOne

`deleteOne(collection: string, filter: string): string`

Delete the first match and return how many documents were removed.

Example: `deleteOne("drinks", "{\"name\":\"Tea\"}")`
