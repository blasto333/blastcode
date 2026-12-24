# blasto:regex

Find and replace text with a pattern.

Example: `isMatch("[0-9]+", "Table 12")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## isMatch

`isMatch(pattern: string, text: string): boolean`

Return true if any part of the text matches the pattern.

Example: `isMatch("[0-9]+", "Table 12")`

## find

`find(pattern: string, text: string): string`

Return the first match. Fail if there is none.

Example: `find("[0-9]+", "Table 12")`

## replaceAll

`replaceAll(pattern: string, text: string, replacement: string): string`

Replace every match. $1 to $9 stand for groups.

Example: `replaceAll("Table ([0-9]+)", "Table 12", "Seat $1")`
