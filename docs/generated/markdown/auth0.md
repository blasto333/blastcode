# blasto:auth0

Look up and create users through the Auth0 API.

Example: `getUser("auth0|1")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getUser

`getUser(id: string): string`

Read one user by ID.

Example: `getUser("auth0|1")`

## createUser

`createUser(body: string): string`

Create a user from JSON.

Example: `createUser("{\"email\":\"sam@example.com\"}")`

## listUsers

`listUsers(query: string): string`

List users with a query string.

Example: `listUsers("q=email:sam@example.com")`
