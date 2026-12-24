# blasto:linear

Query Linear and create or read an issue.

Example: `query("{\"query\":\"{ viewer { id } }\"}")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## query

`query(bodyJson: string): string`

Send a GraphQL request to Linear as JSON.

Example: `query("{\"query\":\"{ viewer { id } }\"}")`

## createIssue

`createIssue(issueJson: string): string`

Create a Linear issue from a JSON body.

Example: `createIssue("{\"title\":\"Tea\"}")`

## getIssue

`getIssue(id: string): string`

Read a Linear issue by ID.

Example: `getIssue("issue-id")`
