# blasto:ups

Call UPS from a Blasto program.

Example: `track("123")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## track

`track(id: string): string`

Track items on UPS and return the reply as text.

Example: `track("123")`

## rate

`rate(json: string): string`

Get rates for items on UPS and return the reply as text.

Example: `rate("{}")`

## ship

`ship(json: string): string`

Ship items on UPS and return the reply as text.

Example: `ship("{}")`
