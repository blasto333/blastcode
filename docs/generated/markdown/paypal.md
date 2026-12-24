# blasto:paypal

Create a PayPal order and capture the payment.

Example: `createOrder("{\"amount\":\"3.00\"}")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## createOrder

`createOrder(json: string): string`

Create an order from JSON.

Example: `createOrder("{\"amount\":\"3.00\"}")`

## getOrder

`getOrder(id: string): string`

Read one order by ID.

Example: `getOrder("order-1")`

## captureOrder

`captureOrder(id: string): string`

Capture payment for an order.

Example: `captureOrder("order-1")`

## listOrders

`listOrders(query: string): string`

List orders that match a search.

Example: `listOrders("open")`
