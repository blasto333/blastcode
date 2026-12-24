# blasto:clerk

Look up and create users through the Clerk API.

Example: `getUser("user_1")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getUser

`getUser(id: string): string`

Read one user by ID.

Example: `getUser("user_1")`

## listUsers

`listUsers(query: string): string`

List users with a query string.

Example: `listUsers("limit=10")`

## createUser

`createUser(body: string): string`

Create a user from JSON.

Example: `createUser("{\"email_address\":[\"sam@example.com\"]}")`
