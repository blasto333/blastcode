# Auth0

**Source preview.** Your café needs to look up a signed-in guest. Auth0 keeps those accounts. This program reads one user.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Read a user

You need an Auth0 tenant and a Management API token. Save this program as `user.blasto`.

```text
import { getUser } from "blasto:auth0";

function main(): void {
    console.log(getUser("auth0|1"));
}
```

```sh
target/release/blasto build user.blasto -o user
export AUTH0_DOMAIN='https://your-tenant.auth0.com'
export AUTH0_TOKEN='your-management-token'
./user
```

It prints the user as JSON text. No AI is involved.

## Keep keys out of the code

The default variables are `AUTH0_DOMAIN`, `AUTH0_TOKEN` and `AUTH0_AUDIENCE`. Never write the token in the source.

## Where it runs

This module works in native programs, native servers and Cloudflare Workers. `blasto test` stays offline.

## Function reference

| Function | Result |
| --- | --- |
| `getUser(id)` | One user as JSON text. |
| `createUser(body)` | The new user as JSON text. |
| `listUsers(query)` | Matching users as JSON text. |
