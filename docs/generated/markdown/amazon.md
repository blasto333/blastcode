# blasto:amazon

List Amazon orders and look up a catalog item.

Example: `listOrders("open")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## listOrders

`listOrders(query: string): string`

List orders that match a search.

Example: `listOrders("open")`

## getOrder

`getOrder(id: string): string`

Read one order by ID.

Example: `getOrder("order-1")`

## listCatalog

`listCatalog(query: string): string`

List catalog items.

Example: `listCatalog("")`

## getCatalogItem

`getCatalogItem(id: string): string`

Read one catalog item by ID.

Example: `getCatalogItem("item-1")`
