# blasto:intercom

Call Intercom from a Blasto program.

Example: `getContact("123")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getContact

`getContact(id: string): string`

Read contact on Intercom and return the reply as text.

Example: `getContact("123")`

## createContact

`createContact(json: string): string`

Create contact on Intercom and return the reply as text.

Example: `createContact("{}")`

## listConversations

`listConversations(): string`

List conversations on Intercom and return the reply as text.

Example: `listConversations()`

## reply

`reply(id: string, json: string): string`

Reply with items on Intercom and return the reply as text.

Example: `reply("123", "{}")`
