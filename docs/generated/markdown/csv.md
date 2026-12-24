# blasto:csv

Read and write rows for a spreadsheet.

Example: `parse("name,price
Tea,3")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## parse

`parse(csvText: string): string`

Read CSV text and return a JSON list of rows, where every cell is text.

Example: `parse("name,price
Tea,3")`

## parseRecords

`parseRecords(csvText: string): string`

Read CSV text whose first row names the columns and return a JSON list of objects.

Example: `parseRecords("name,price
Tea,3")`

## stringify

`stringify(jsonText: string): string`

Turn a JSON list of rows into CSV text.

Example: `stringify("[[\"name\",\"price\"],[\"Tea\",\"3\"]]")`

## stringifyRecords

`stringifyRecords(jsonText: string): string`

Turn a JSON list of objects into CSV text, with their names in the first row.

Example: `stringifyRecords("[{\"name\":\"Tea\"}]")`
