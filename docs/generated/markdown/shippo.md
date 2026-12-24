# blasto:shippo

Call Shippo from a Blasto program.

Example: `createShipment("{}")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## createShipment

`createShipment(json: string): string`

Create shipment on Shippo and return the reply as text.

Example: `createShipment("{}")`

## getRates

`getRates(id: string): string`

Read rates on Shippo and return the reply as text.

Example: `getRates("123")`

## createTransaction

`createTransaction(json: string): string`

Create transaction on Shippo and return the reply as text.

Example: `createTransaction("{}")`

## getTracking

`getTracking(id: string, id2: string): string`

Read tracking on Shippo and return the reply as text.

Example: `getTracking("123", "abc")`
