# AWS

**Source preview.** Your café keeps today's menu in Amazon S3, a service that stores files online. This program saves the menu there and reads it back. The same module can also send a message to a queue and read a secret.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Save a menu

You need an AWS account and an S3 bucket. A bucket is a named place for files. [Create one](https://docs.aws.amazon.com/AmazonS3/latest/userguide/create-bucket-overview.html) first, then use its name instead of `cafe-menu`. AWS may charge for storage and requests.

Save this program as `menu.blasto`.

```text
import { s3Get, s3Put } from "blasto:aws";

function main(): void {
    s3Put("cafe-menu", "today.txt", "Tea 3, Cake 5");
    console.log(s3Get("cafe-menu", "today.txt"));
}
```

Build it. Then tell it which region your bucket is in and run it. A region is the group of data centers you picked for the bucket. The program also needs [your AWS sign-in](#sign-in-without-a-key-in-the-code).

```sh
target/release/blasto build menu.blasto -o menu
export AWS_REGION='us-east-1'
./menu
```

It prints the menu.

```text
Tea 3, Cake 5
```

The first build downloads Rust packages and can take several minutes. No AI is involved.

## Sign in without a key in the code

Blasto never accepts an AWS key in a `.blasto` file. There is no option for one. The AWS SDK finds your sign-in when the program runs. It checks these variables first.

| Variable | What it holds |
| --- | --- |
| `AWS_ACCESS_KEY_ID` | The ID of an access key. |
| `AWS_SECRET_ACCESS_KEY` | The secret part of that key. |
| `AWS_SESSION_TOKEN` | A token that comes with a temporary key. |
| `AWS_REGION` | The region, such as `us-east-1`. |

If they are not set, the SDK tries the other [standard places](https://docs.aws.amazon.com/sdkref/latest/guide/standardized-credentials.html). These include the profile saved by the AWS command line tool and the role of a server that runs on AWS. Use a role or a temporary key when you can. Allow only the actions your program needs.

To read the region from another variable, give its name.

```text
s3Get("cafe-menu", "today.txt", { regionEnv: "CAFE_REGION" })
```

The compiler rejects anything that does not look like a variable name and does not repeat it in the error. It also rejects an AWS access key ID in that spot. This check cannot spot every secret, so review your code before you share it.

## Plan for a failure

A call by itself stops the program when it fails. Add a backup after `??` or read the reason in an `else` block.

```text
if (const menu = s3Get("cafe-menu", "today.txt")) {
    console.log(menu);
} else (const reason) {
    console.log(reason);
}
```

If there is no such file, the reason is `no object is saved under this key`. AWS says `these AWS credentials may not do that` instead when you may not list the files in the bucket.

`blasto test` never opens a connection. Every call fails with `the network is off in tests`, so you can test your backup.

## Send a message to a queue

A queue holds messages until another program picks them up. `sqsSend` puts one in an Amazon SQS queue and returns the ID that AWS gave it.

```text
const id = sqsSend("https://sqs.us-east-1.amazonaws.com/123456789012/orders", "One tea");
```

Use the full address of the queue. You can copy it from the AWS console. It works with standard queues. FIFO queues need extra settings that `sqsSend` does not have.

A standard queue can deliver a message more than once. Write the program that reads it so a repeat does no harm.

## Read a secret

Secrets Manager keeps passwords and keys for your programs. `getSecret` returns the current value as text.

```text
const password = getSecret("cafe/database");
```

Use the name of the secret or its ARN, which is its full AWS name. Do not print the value or put it in a web page.

## Where it runs

Use this module in a native program or a native server. It does not run on Cloudflare Workers. The AWS SDK for Rust opens its own secure connections, and a Blasto program in a Worker cannot do that. The compiler stops before it builds anything.

```text
`blasto:aws` does not support Cloudflare Workers. Use a native program or a native server
```

Blasto does not sign AWS requests with code of its own. In a Worker, you have two other choices.

- Put the AWS call in a small native server and call that server with [`blasto:http`](http.md#use-it-in-a-cloudflare-worker). Check who is asking before the server answers.
- Keep the file in Cloudflare R2, which also stores files. Read it from the JavaScript part of your Worker with an [R2 binding](https://developers.cloudflare.com/r2/api/workers/workers-api-usage/). Blasto has no R2 function yet.

Browser, CGI, assembly and `--target` builds do not support these calls either. See [where modules work](stdlib.md#where-modules-work).

## Function reference

| Function | Result |
| --- | --- |
| `s3Get(bucket, key)` | The text of the file. It fails if there is none. |
| `s3Put(bucket, key, body)` | `OK`. It replaces an older file with the same key. |
| `s3Delete(bucket, key)` | `OK`, even if there was no such file. |
| `sqsSend(queueUrl, message)` | The ID of the message. |
| `getSecret(secretId)` | The current value of the secret. |

Every input is a string. Every function returns a `string` and accepts options in braces at the end. In S3, a key is the name of a file inside a bucket. It is not a password.

| Option | Default | Use |
| --- | --- | --- |
| `regionEnv` | The SDK looks for `AWS_REGION` first | The variable with the region. |

## Limits

- Files and messages hold UTF-8 text up to 1 MiB. A queue can have a lower limit of its own. `s3Put` marks the file as plain text.
- `getSecret` reads text secrets. It fails for a secret saved as bytes.
- `blasto:gcp` also has a `getSecret`. Import each one in its own file.
- A call stops after 30 seconds in a native program and after 4 seconds in a native server. Finding your sign-in counts too.
- The AWS SDK can try again after a short network problem. A call that ran out of time may still have changed something.

| Reason | What to check |
| --- | --- |
| `missing environment variable AWS_REGION` | The region is set where the program runs. |
| `could not sign the request. Check the AWS credentials` | The program can find your sign-in. |
| `AWS refused the credentials` | The key is active and has no typing mistakes. |
| `the AWS credentials have expired` | Get a new temporary key. |
| `these AWS credentials may not do that` | The permissions of the user or role. |
| `the bucket is in another region` | `AWS_REGION` matches the region of the bucket. |
| `could not connect to AWS` | The network, and the spelling of the region. |
| `AWS took too long to answer` | The network. The SDK may also be looking for a sign-in that is not there. |
| `the AWS call failed` | In a small container, install the `ca-certificates` package. The SDK needs it to check that it is talking to AWS. |

Reasons never include a key, a message, a secret or a credential.
