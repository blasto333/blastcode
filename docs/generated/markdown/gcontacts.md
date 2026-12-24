# blasto:gcontacts

Find a customer and save a new contact.

Example: `listContacts("Sam")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## listContacts

`listContacts(query: string): string`

List contacts that match a search.

Example: `listContacts("Sam")`

## getContact

`getContact(id: string): string`

Read one contact by ID.

Example: `getContact("contact-1")`

## createContact

`createContact(json: string): string`

Create a contact from JSON.

Example: `createContact("{\"name\":\"Sam\"}")`

## updateContact

`updateContact(id: string, json: string): string`

Update a contact from JSON.

Example: `updateContact("contact-1", "{\"name\":\"Sam\"}")`

## deleteContact

`deleteContact(id: string): string`

Delete a contact.

Example: `deleteContact("contact-1")`
