# Reddit

**Source preview.** Read a subreddit and submit a post.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

It works in native programs, servers and Cloudflare Workers.

## Try a call

Save this program as `reddit.blasto`.

```text
import { listPosts } from "blasto:reddit";

function main(): void {
    console.log(listPosts("tea"));
}
```

You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file.

```sh
target/release/blasto build reddit.blasto -o reddit
export REDDIT_ACCESS_TOKEN='your-token'
./reddit
```

No AI is involved.

## Point at a test server

Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`.

```text
listPosts("tea", { urlEnv: "REDDIT_API_URL", tokenEnv: "REDDIT_ACCESS_TOKEN" })
```

## Function reference

| Function | Result |
| --- | --- |
| `listPosts` | JSON text or `OK`. |
| `getPost` | JSON text or `OK`. |
| `submitPost` | JSON text or `OK`. |
| `comment` | JSON text or `OK`. |

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"REDDIT_ACCESS_TOKEN"` | The variable with the access token or password. |
| `urlEnv` | `"REDDIT_API_URL"` | The variable with the base address. Default host: `REDDIT_API_URL`, or `https://oauth.reddit.com` when that variable is empty. |

`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
