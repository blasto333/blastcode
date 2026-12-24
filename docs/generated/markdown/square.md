# blasto:square

List payments and save a customer in Square.

Example: `listPayments("today")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## listPayments

`listPayments(query: string): string`

List payments that match a search.

Example: `listPayments("today")`

## getPayment

`getPayment(id: string): string`

Read one payment by ID.

Example: `getPayment("pay-1")`

## listCustomers

`listCustomers(query: string): string`

List customers that match a search.

Example: `listCustomers("Sam")`

## createCustomer

`createCustomer(json: string): string`

Create a customer from JSON.

Example: `createCustomer("{\"name\":\"Sam\"}")`

## listCatalog

`listCatalog(query: string): string`

List catalog items.

Example: `listCatalog("")`
