# blasto:airtable

List and update rows in a café base.

Example: `listRecords("base-1", "Menu")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## listRecords

`listRecords(base: string, table: string): string`

List records in a table.

Example: `listRecords("base-1", "Menu")`

## getRecord

`getRecord(base: string, table: string, id: string): string`

Read one record by ID.

Example: `getRecord("base-1", "Menu", "rec-1")`

## createRecord

`createRecord(base: string, table: string, json: string): string`

Create a record from JSON.

Example: `createRecord("base-1", "Menu", "{\"name\":\"Tea\"}")`

## updateRecord

`updateRecord(base: string, table: string, id: string, json: string): string`

Update a record from JSON.

Example: `updateRecord("base-1", "Menu", "rec-1", "{\"name\":\"Tea\"}")`

## deleteRecord

`deleteRecord(base: string, table: string, id: string): string`

Delete a record.

Example: `deleteRecord("base-1", "Menu", "rec-1")`
