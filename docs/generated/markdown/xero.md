# blasto:xero

Call Xero from a Blasto program.

Example: `getOrganisation()`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getOrganisation

`getOrganisation(): string`

Read organisation on Xero and return the reply as text.

Example: `getOrganisation()`

## getInvoices

`getInvoices(): string`

Read invoices on Xero and return the reply as text.

Example: `getInvoices()`

## createInvoice

`createInvoice(json: string): string`

Create invoice on Xero and return the reply as text.

Example: `createInvoice("{}")`

## getContacts

`getContacts(): string`

Read contacts on Xero and return the reply as text.

Example: `getContacts()`
