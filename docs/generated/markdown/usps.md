# blasto:usps

Call USPS from a Blasto program.

Example: `track("123")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## track

`track(id: string): string`

Track items on USPS and return the reply as text.

Example: `track("123")`

## rate

`rate(json: string): string`

Get rates for items on USPS and return the reply as text.

Example: `rate("{}")`

## createLabel

`createLabel(json: string): string`

Create label on USPS and return the reply as text.

Example: `createLabel("{}")`
