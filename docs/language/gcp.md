# Google Cloud

**Source preview.** Your café keeps today's menu in Cloud Storage, Google's service for storing files online. This program saves the menu there and reads it back. The same module can also publish a message and read a secret.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Save a menu

You need a Google Cloud project and a Cloud Storage bucket. A bucket is a named place for files. [Create one](https://cloud.google.com/storage/docs/creating-buckets) first, then use its name instead of `cafe-menu`. Google may charge for storage and requests.

Save this program as `menu.blasto`.

```text
import { storageGet, storagePut } from "blasto:gcp";

function main(): void {
    storagePut("cafe-menu", "today.txt", "Tea 3, Cake 5");
    console.log(storageGet("cafe-menu", "today.txt"));
}
```

Build it. Then sign in on your computer with Google's [`gcloud` tool](https://cloud.google.com/sdk/docs/install) and run it.

```sh
target/release/blasto build menu.blasto -o menu
gcloud auth application-default login
./menu
```

It prints the menu.

```text
Tea 3, Cake 5
```

The first build downloads Rust packages and can take several minutes. No AI is involved.

## Sign in without a key in the code

Blasto never accepts a Google key or token in a `.blasto` file. There is no option for one. Google's libraries find your sign-in when the program runs. Google calls this [Application Default Credentials](https://cloud.google.com/docs/authentication/application-default-credentials). They look in this order.

1. The file named by the `GOOGLE_APPLICATION_CREDENTIALS` environment variable. Put the path of the file in the variable, not the key itself.
2. The sign-in saved by `gcloud auth application-default login`.
3. The service account of the Google Cloud server that runs the program.

Use the third choice for a program that runs on Google Cloud, so there is no key file to lose. Never save a key file in your project. Allow only the actions your program needs.

## Plan for a failure

A call by itself stops the program when it fails. Add a backup after `??` or read the reason in an `else` block.

```text
if (const menu = storageGet("cafe-menu", "today.txt")) {
    console.log(menu);
} else (const reason) {
    console.log(reason);
}
```

If there is no such file, the reason is `no object has this name in this bucket`. Google says `these Google credentials may not do that` instead when you may not list the files in the bucket.

`blasto test` never opens a connection. Every call fails with `the network is off in tests`, so you can test your backup.

To try a native program against a server on this computer, set `GOOGLE_CLOUD_API_URL` to a local address such as `http://127.0.0.1:8080`. `STORAGE_EMULATOR_HOST` can hold the same kind of address. A local call sends `Authorization: Bearer local-token`. Any other value is refused.

## Name your project

A topic or a secret belongs to a project. Put the project ID in `GOOGLE_CLOUD_PROJECT` and use short names in the code.

```sh
export GOOGLE_CLOUD_PROJECT='cafe-project'
```

To use another variable, give its name.

```text
getSecret("menu-key", { projectEnv: "CAFE_PROJECT" })
```

The compiler rejects anything that does not look like a variable name and does not repeat it in the error. This check cannot spot every secret, so review your code before you share it.

A full name such as `projects/cafe-project/topics/orders` needs no variable. The storage functions need no project either.

## Publish a message

Pub/Sub passes messages between programs. You publish to a topic, and every program that subscribed to it gets a copy. `pubsubPublish` returns the ID that Google gave the message.

```text
const id = pubsubPublish("orders", "One tea");
```

Create the topic first. Pub/Sub can deliver a message more than once. Write the program that reads it so a repeat does no harm.

## Read a secret

Secret Manager keeps passwords and keys for your programs. `getSecret` returns the latest version as text.

```text
const password = getSecret("database-password");
```

To read one version, write the full name, such as `projects/cafe-project/secrets/database-password/versions/2`. Do not print the value or put it in a web page.

## Where it runs

Use this module in a native program or a native server. It does not run on Cloudflare Workers. Google's Rust libraries open their own secure connections and read your sign-in from files or from Google's servers. A Blasto program in a Worker cannot do that. The compiler stops before it builds anything.

```text
`blasto:gcp` does not support Cloudflare Workers. Use a native program or a native server
```

Blasto does not replace Google's libraries with code of its own. For a Worker, put the Google Cloud call in a small native server and call that server with [`blasto:http`](http.md#use-it-in-a-cloudflare-worker). Check who is asking before the server answers.

Browser, CGI, assembly and non-desktop `--target` builds do not support these calls either. See [where modules work](stdlib.md#where-modules-work).

## Function reference

| Function | Result |
| --- | --- |
| `storageGet(bucket, object)` | The text of the file. It fails if there is none. |
| `storagePut(bucket, object, body)` | `OK`. It replaces an older file with the same name. |
| `storageDelete(bucket, object)` | `OK`. It fails if there is no such file. |
| `pubsubPublish(topic, message)` | The ID of the message. |
| `getSecret(name)` | The latest value of the secret. |

Every input is a string. Every function returns a `string` and accepts options in braces at the end. In Cloud Storage, an object is a file inside a bucket.

| Option | Default | Use |
| --- | --- | --- |
| `projectEnv` | `"GOOGLE_CLOUD_PROJECT"` | The variable with the project ID. Only short topic and secret names need it. |

## Limits

- Files and messages hold UTF-8 text up to 1 MiB. `storagePut` marks the file as plain text.
- `blasto:aws` and `blasto:azure` also have a `getSecret`. Import each one in its own file.
- A call stops after 30 seconds in a native program and after 4 seconds in a native server. Finding your sign-in counts too.
- Google's libraries can try again after a short network problem. A call that ran out of time may still have changed something.

| Reason | What to check |
| --- | --- |
| `could not load the Google credentials. Check GOOGLE_APPLICATION_CREDENTIALS` | The variable holds the path of a file the program can read. |
| `could not sign in with the Google credentials` | Sign in again with `gcloud` or replace the key file. |
| `missing environment variable GOOGLE_CLOUD_PROJECT` | The project ID is set, or the code uses a full name. |
| `these Google credentials may not do that` | The roles of the account, and that the service is turned on in the project. |
| `Google Cloud took too long to answer` | The network. The libraries may also be looking for a sign-in that is not there. |
| `Google Cloud rejected the request with code FAILED_PRECONDITION` | For a secret, the latest version is not disabled or destroyed. |

Reasons never include a name, a message, a secret or a credential.
