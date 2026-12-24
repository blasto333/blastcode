# blasto:quickbooks

Call QuickBooks from a Blasto program.

Example: `getCompany("123")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getCompany

`getCompany(id: string): string`

Read company on QuickBooks and return the reply as text.

Example: `getCompany("123")`

## getInvoice

`getInvoice(companyId: string, id: string): string`

Read invoice on QuickBooks and return the reply as text.

Example: `getInvoice("c1", "123")`

## createInvoice

`createInvoice(id: string, json: string): string`

Create invoice on QuickBooks and return the reply as text.

Example: `createInvoice("123", "{}")`

## query

`query(id: string, query: string): string`

Run a query on QuickBooks and return the reply as text.

Example: `query("123", "tea")`
