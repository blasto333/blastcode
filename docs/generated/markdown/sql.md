# blasto:sql

Read and change rows in PostgreSQL, MySQL, SQLite or Cloudflare D1.

Example: `query("SELECT name FROM drinks", "[]")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## query

`query(sql: string, params?: string): string`

Run a statement and return every row as a JSON list of objects.

Example: `query("SELECT name FROM drinks", "[]")`

## queryOne

`queryOne(sql: string, params?: string): string`

Return the first row as a JSON object. Fail if there is none.

Example: `queryOne("SELECT name FROM drinks WHERE id = ?", "[1]")`

## execute

`execute(sql: string, params?: string): string`

Run a change and return how many rows changed, as text.

Example: `execute("UPDATE drinks SET price = ?", "[3]")`

## transaction

`transaction(statements: string): string`

Run a list of statements together. Return how many rows each one changed.

Example: `transaction("[\"UPDATE drinks SET stock = stock - 1\",\"INSERT INTO sales (name) VALUES ('Tea')\"]")`
