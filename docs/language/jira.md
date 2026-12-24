# Jira

**Source preview.** Search issues and add a comment.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `jira.blasto`.

```text
import { searchIssues } from "blasto:jira";

function main(): void {
    console.log(searchIssues("tea"));
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build jira.blasto -o jira
export JIRA_ACCESS_TOKEN='your-token'
./jira
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
searchIssues("tea", { urlEnv: "JIRA_URL", tokenEnv: "JIRA_ACCESS_TOKEN" })
```

## Function reference

| Function | Result |
| --- | --- |
| `searchIssues` | JSON text or `OK`. |
| `getIssue` | JSON text or `OK`. |
| `createIssue` | JSON text or `OK`. |
| `updateIssue` | JSON text or `OK`. |
| `commentIssue` | JSON text or `OK`. |
| `deleteIssue` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"JIRA_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"JIRA_URL"` | The variable with the base address. Default host: `JIRA_URL`. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
