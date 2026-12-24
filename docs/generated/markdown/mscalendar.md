# blasto:mscalendar

List Outlook calendar events and add a booking.

Example: `listEvents("today")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## listEvents

`listEvents(query: string): string`

List events that match a search.

Example: `listEvents("today")`

## getEvent

`getEvent(id: string): string`

Read one event by ID.

Example: `getEvent("event-1")`

## createEvent

`createEvent(json: string): string`

Create an event from JSON.

Example: `createEvent("{\"title\":\"Tasting\"}")`

## updateEvent

`updateEvent(id: string, json: string): string`

Update an event from JSON.

Example: `updateEvent("event-1", "{\"title\":\"Tasting\"}")`

## deleteEvent

`deleteEvent(id: string): string`

Delete an event.

Example: `deleteEvent("event-1")`
