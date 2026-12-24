# blasto:notion

Read, search and create Notion pages.

Example: `getPage("page-id")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getPage

`getPage(id: string): string`

Read a Notion page by ID.

Example: `getPage("page-id")`

## queryDatabase

`queryDatabase(id: string, bodyJson: string): string`

Query a Notion database with a JSON body.

Example: `queryDatabase("db-id", "{}")`

## createPage

`createPage(bodyJson: string): string`

Create a Notion page from a JSON body.

Example: `createPage("{\"parent\":{}}")`

## search

`search(bodyJson: string): string`

Search Notion with a JSON body.

Example: `search("{\"query\":\"Tea\"}")`
