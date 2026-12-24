# Clerk

**Source preview.** Your café uses Clerk for sign-in. This program reads one user from the Clerk API.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Read a user

You need a Clerk secret key. Save this program as `user.blasto`.

```text
import { getUser } from "blasto:clerk";

function main(): void {
    console.log(getUser("user_1"));
}
```

```sh
target/release/blasto build user.blasto -o user
export CLERK_API_URL='https://api.clerk.com'
export CLERK_SECRET_KEY='your-secret-key'
./user
```

It prints the user as JSON text. No AI is involved.

## Keep keys out of the code

The default variables are `CLERK_API_URL`, `CLERK_SECRET_KEY` and `CLERK_FRONTEND_API`. Never write the secret in the source.

## Where it runs

This module works in native programs, native servers and Cloudflare Workers. `blasto test` stays offline.

## Function reference

| Function | Result |
| --- | --- |
| `getUser(id)` | One user as JSON text. |
| `listUsers(query)` | Matching users as JSON text. |
| `createUser(body)` | The new user as JSON text. |
