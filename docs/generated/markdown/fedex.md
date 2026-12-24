# blasto:fedex

Call FedEx from a Blasto program.

Example: `track("{}")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## track

`track(json: string): string`

Track items on FedEx and return the reply as text.

Example: `track("{}")`

## rate

`rate(json: string): string`

Get rates for items on FedEx and return the reply as text.

Example: `rate("{}")`

## ship

`ship(json: string): string`

Ship items on FedEx and return the reply as text.

Example: `ship("{}")`
