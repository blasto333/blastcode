# blasto:docusign

List envelopes and send a document for signature.

Example: `listEnvelopes("sent")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## listEnvelopes

`listEnvelopes(query: string): string`

List envelopes that match a search.

Example: `listEnvelopes("sent")`

## getEnvelope

`getEnvelope(id: string): string`

Read one envelope by ID.

Example: `getEnvelope("env-1")`

## createEnvelope

`createEnvelope(json: string): string`

Create an envelope from JSON.

Example: `createEnvelope("{\"subject\":\"Menu\"}")`

## updateEnvelope

`updateEnvelope(id: string, json: string): string`

Update an envelope from JSON.

Example: `updateEnvelope("env-1", "{\"status\":\"sent\"}")`
