# blasto:zendesk

Call Zendesk from a Blasto program.

Example: `getTicket("123")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getTicket

`getTicket(id: string): string`

Read ticket on Zendesk and return the reply as text.

Example: `getTicket("123")`

## createTicket

`createTicket(json: string): string`

Create ticket on Zendesk and return the reply as text.

Example: `createTicket("{}")`

## listTickets

`listTickets(): string`

List tickets on Zendesk and return the reply as text.

Example: `listTickets()`

## updateTicket

`updateTicket(id: string, json: string): string`

Change ticket on Zendesk and return the reply as text.

Example: `updateTicket("123", "{}")`
