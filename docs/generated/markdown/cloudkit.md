# blasto:cloudkit

Call CloudKit from a Blasto program.

Example: `queryRecords("123", "{}")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## queryRecords

`queryRecords(id: string, json: string): string`

Call queryRecords on CloudKit and return the reply as text.

Example: `queryRecords("123", "{}")`

## lookupRecords

`lookupRecords(id: string, json: string): string`

Look up records on CloudKit and return the reply as text.

Example: `lookupRecords("123", "{}")`

## modifyRecords

`modifyRecords(id: string, json: string): string`

Change records on CloudKit and return the reply as text.

Example: `modifyRecords("123", "{}")`
