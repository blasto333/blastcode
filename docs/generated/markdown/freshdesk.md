# blasto:freshdesk

Call Freshdesk from a Blasto program.

Example: `getTicket("123")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getTicket

`getTicket(id: string): string`

Read ticket on Freshdesk and return the reply as text.

Example: `getTicket("123")`

## createTicket

`createTicket(json: string): string`

Create ticket on Freshdesk and return the reply as text.

Example: `createTicket("{}")`

## listTickets

`listTickets(): string`

List tickets on Freshdesk and return the reply as text.

Example: `listTickets()`

## updateTicket

`updateTicket(id: string, json: string): string`

Change ticket on Freshdesk and return the reply as text.

Example: `updateTicket("123", "{}")`
