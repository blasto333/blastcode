# blasto:jira

Search and update issues in Jira.

Example: `searchIssues("tea")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## searchIssues

`searchIssues(query: string): string`

Search issues.

Example: `searchIssues("tea")`

## getIssue

`getIssue(id: string): string`

Read one issue by ID.

Example: `getIssue("CAFE-1")`

## createIssue

`createIssue(json: string): string`

Create an issue from JSON.

Example: `createIssue("{\"summary\":\"Order tea\"}")`

## updateIssue

`updateIssue(id: string, json: string): string`

Update an issue from JSON.

Example: `updateIssue("CAFE-1", "{\"summary\":\"Order tea\"}")`

## commentIssue

`commentIssue(id: string, json: string): string`

Add a comment to an issue.

Example: `commentIssue("CAFE-1", "{\"body\":\"Done\"}")`

## deleteIssue

`deleteIssue(id: string): string`

Delete an issue.

Example: `deleteIssue("CAFE-1")`
