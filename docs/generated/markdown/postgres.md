# blasto:postgres

Read and change rows in PostgreSQL, or through a REST gateway.

Example: `query("SELECT name FROM drinks")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## query

`query(sql: string, params?: string): string`

Run a statement and return every row as a JSON list of objects.

Example: `query("SELECT name FROM drinks")`

## queryOne

`queryOne(sql: string, params?: string): string`

Return the first row as a JSON object. Fail if there is none.

Example: `queryOne("SELECT name FROM drinks WHERE id = $1", "[1]")`

## execute

`execute(sql: string, params?: string): string`

Run a change and return how many rows changed, as text.

Example: `execute("UPDATE drinks SET price = $1", "[3]")`
