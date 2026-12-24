# blasto:easypost

Call EasyPost from a Blasto program.

Example: `createShipment("{}")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## createShipment

`createShipment(json: string): string`

Create shipment on EasyPost and return the reply as text.

Example: `createShipment("{}")`

## buyShipment

`buyShipment(id: string, json: string): string`

Buy shipment on EasyPost and return the reply as text.

Example: `buyShipment("123", "{}")`

## getTracker

`getTracker(id: string): string`

Read tracker on EasyPost and return the reply as text.

Example: `getTracker("123")`

## createTracker

`createTracker(json: string): string`

Create tracker on EasyPost and return the reply as text.

Example: `createTracker("{}")`
