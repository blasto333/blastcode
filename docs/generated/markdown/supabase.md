# blasto:supabase

Read and change tables through the Supabase REST API.

Example: `select("menu", "select=name")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## select

`select(table: string, query: string): string`

Read rows from a table with a PostgREST query.

Example: `select("menu", "select=name")`

## insert

`insert(table: string, row: string): string`

Insert one JSON row into a table.

Example: `insert("menu", "{\"name\":\"Tea\"}")`

## update

`update(table: string, query: string, row: string): string`

Change matching rows with a JSON object.

Example: `update("menu", "name=eq.Tea", "{\"price\":3}")`

## remove

`remove(table: string, query: string): string`

Delete matching rows from a table.

Example: `remove("menu", "name=eq.Tea")`
