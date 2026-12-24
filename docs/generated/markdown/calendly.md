# blasto:calendly

List Calendly events and cancel a booking.

Example: `getUser()`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getUser

`getUser(): string`

Read the signed-in user.

Example: `getUser()`

## listEvents

`listEvents(query: string): string`

List events that match a search.

Example: `listEvents("today")`

## getEvent

`getEvent(id: string): string`

Read one event by ID.

Example: `getEvent("event-1")`

## listInvitees

`listInvitees(id: string): string`

List invitees for an event.

Example: `listInvitees("event-1")`

## cancelEvent

`cancelEvent(id: string, json: string): string`

Cancel an event.

Example: `cancelEvent("event-1", "{\"reason\":\"Closed\"}")`
