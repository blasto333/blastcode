# blasto:gslides

Create a short slide deck for the daily specials.

Example: `getPresentation("deck-1")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getPresentation

`getPresentation(id: string): string`

Read a slide deck by ID.

Example: `getPresentation("deck-1")`

## createPresentation

`createPresentation(json: string): string`

Create a slide deck from JSON.

Example: `createPresentation("{\"title\":\"Specials\"}")`

## updatePresentation

`updatePresentation(id: string, json: string): string`

Update a slide deck from JSON.

Example: `updatePresentation("deck-1", "{\"title\":\"Specials\"}")`
