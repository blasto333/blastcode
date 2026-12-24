# blasto:gsheets

Read and write the prices on a café spreadsheet.

Example: `getSpreadsheet("sheet-1")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getSpreadsheet

`getSpreadsheet(id: string): string`

Read a spreadsheet by ID.

Example: `getSpreadsheet("sheet-1")`

## getValues

`getValues(id: string, range: string): string`

Read cells from a named range.

Example: `getValues("sheet-1", "A1:B2")`

## updateValues

`updateValues(id: string, range: string, json: string): string`

Write cells in a named range.

Example: `updateValues("sheet-1", "A1:B2", "[[\"Tea\",\"3\"]]")`

## createSpreadsheet

`createSpreadsheet(json: string): string`

Create a spreadsheet from JSON.

Example: `createSpreadsheet("{\"title\":\"Prices\"}")`
