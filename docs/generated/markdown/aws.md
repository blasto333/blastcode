# blasto:aws

Save files in S3, send messages with SQS and read secrets on AWS.

Example: `s3Get("cafe", "menu.txt")`

Native: yes. Workers: no. WASI: no. Browser: no.

## s3Get

`s3Get(bucket: string, key: string): string`

Read a text file from S3. Fail if there is none.

Example: `s3Get("cafe", "menu.txt")`

## s3Put

`s3Put(bucket: string, key: string, body: string): string`

Save text in S3. Replace an older file with the same key.

Example: `s3Put("cafe", "menu.txt", "Tea")`

## s3Delete

`s3Delete(bucket: string, key: string): string`

Delete an S3 object. Succeed even if it was already gone.

Example: `s3Delete("cafe", "menu.txt")`

## sqsSend

`sqsSend(queueUrl: string, message: string): string`

Send a message to SQS and return the message ID.

Example: `sqsSend("https://sqs.example/queue", "Tea")`

## getSecret

`getSecret(secretId: string): string`

Read the current value of an AWS secret.

Example: `getSecret("cafe/menu-token")`
