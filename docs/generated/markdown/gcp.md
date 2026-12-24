# blasto:gcp

Save files, send messages and read secrets on Google Cloud.

Example: `storageGet("cafe", "menu.txt")`

Native: yes. Workers: no. WASI: no. Browser: no.

## storageGet

`storageGet(bucket: string, object: string): string`

Read a text object from Cloud Storage. Fail if there is none.

Example: `storageGet("cafe", "menu.txt")`

## storagePut

`storagePut(bucket: string, object: string, body: string): string`

Save text in Cloud Storage. Replace an older object with the same name.

Example: `storagePut("cafe", "menu.txt", "Tea")`

## storageDelete

`storageDelete(bucket: string, object: string): string`

Delete a Cloud Storage object. Fail if there is none.

Example: `storageDelete("cafe", "menu.txt")`

## pubsubPublish

`pubsubPublish(topic: string, message: string): string`

Publish a message and return its ID.

Example: `pubsubPublish("orders", "Tea")`

## getSecret

`getSecret(name: string): string`

Read the latest value of a Google Cloud secret.

Example: `getSecret("menu-token")`
