# blasto:sqs

Send, receive and delete messages on Amazon SQS.

Example: `send("https://sqs.example/queue", "Tea")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## send

`send(queueUrl: string, message: string): string`

Send a message to SQS and return the reply.

Example: `send("https://sqs.example/queue", "Tea")`

## receive

`receive(queueUrl: string): string`

Read waiting messages from a queue.

Example: `receive("https://sqs.example/queue")`

## delete

`delete(queueUrl: string, receipt: string): string`

Delete a received message with its receipt handle.

Example: `delete("https://sqs.example/queue", "receipt")`
