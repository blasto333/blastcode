# Amazon SQS

**Source preview.** Your café puts each order on an Amazon SQS queue. This program sends one message. [`blasto:aws`](aws.md) can also send a message. This module adds receive and delete, and it works in a Worker through REST.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Send an order

Save this program as `order.blasto`.

```text
import { send } from "blasto:sqs";

function main(): void {
    console.log(send("https://sqs.us-east-1.amazonaws.com/123/orders", "Tea"));
}
```

```sh
target/release/blasto build order.blasto -o order
export AWS_REGION='us-east-1'
./order
```

For a local test, set `SQS_ENDPOINT_URL`. A Worker also needs `AWS_ACCESS_KEY_ID` and `AWS_SECRET_ACCESS_KEY`.

## Function reference

| Function | Result |
| --- | --- |
| `send(queue, message)` | The message ID, or the gateway reply. |
| `receive(queue)` | One waiting message as JSON text. |
| `delete(queue, receipt)` | `OK` when the message is gone. |
