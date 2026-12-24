# Standard library

Generated from `blasto 0.6.0` with `blasto doc --stdlib`.

## blasto:http

Send requests to web services and return the reply as text.

Guide: `docs/language/http.md`

| Function | Result | What it does |
| --- | --- | --- |
| `get(url: string): string` | `string` | Fetch a URL with GET and return the reply as text. |
| `post(url: string, body: string): string` | `string` | Send a POST body and return the reply as text. |
| `put(url: string, body: string): string` | `string` | Send a PUT body and return the reply as text. |
| `patch(url: string, body: string): string` | `string` | Send a PATCH body and return the reply as text. |
| `del(url: string): string` | `string` | Send DELETE. JavaScript reserves the word delete. |
| `request(method: GET \| POST \| PUT \| PATCH \| DELETE \| HEAD \| OPTIONS, url: string, body: string): string` | `string` | Send a named method. Choose GET, POST, PUT, PATCH, DELETE, HEAD or OPTIONS. |
| `getFull(url: string): string` | `string` | Fetch a URL with GET and return the whole reply as JSON, whatever the status is. |
| `postFull(url: string, body: string): string` | `string` | Send a POST body and return the whole reply as JSON, whatever the status is. |
| `requestFull(method: GET \| POST \| PUT \| PATCH \| DELETE \| HEAD \| OPTIONS, url: string, body: string): string` | `string` | Send a named method and return the whole reply as JSON, whatever the status is. |
| `getBytes(url: string): string` | `string` | Fetch a URL with GET and return the body as base64. |
| `postBytes(url: string, bodyBase64: string): string` | `string` | Send POST bytes written as base64 and return the reply as text. |
| `requestBytes(method: GET \| POST \| PUT \| PATCH \| DELETE \| HEAD \| OPTIONS, url: string, bodyBase64: string): string` | `string` | Send bytes with a named method and return the whole reply as JSON. |
| `postJson(url: string, json: string): string` | `string` | POST JSON text. Check that the body and the reply are JSON. |
| `requestJson(method: GET \| POST \| PUT \| PATCH \| DELETE \| HEAD \| OPTIONS, url: string, json: string): string` | `string` | Send JSON with a named method. Leave json empty for GET. |
| `postForm(url: string, fields: string): string` | `string` | POST a JSON object of form fields. Spaces and accents are encoded. |
| `postMultipart(url: string, parts: string): string` | `string` | POST a JSON list of text or file parts. |

## blasto:sql

Read and change rows in PostgreSQL, MySQL, SQLite or Cloudflare D1.

Guide: `docs/language/sql.md`

| Function | Result | What it does |
| --- | --- | --- |
| `query(sql: string, params?: string): string` | `string` | Run a statement and return every row as a JSON list of objects. |
| `queryOne(sql: string, params?: string): string` | `string` | Return the first row as a JSON object. Fail if there is none. |
| `execute(sql: string, params?: string): string` | `string` | Run a change and return how many rows changed, as text. |
| `transaction(statements: string): string` | `string` | Run a list of statements together. Return how many rows each one changed. |

## blasto:postgres

Read and change rows in PostgreSQL, or through a REST gateway.

Guide: `docs/language/postgres.md`

| Function | Result | What it does |
| --- | --- | --- |
| `query(sql: string, params?: string): string` | `string` | Run a statement and return every row as a JSON list of objects. |
| `queryOne(sql: string, params?: string): string` | `string` | Return the first row as a JSON object. Fail if there is none. |
| `execute(sql: string, params?: string): string` | `string` | Run a change and return how many rows changed, as text. |

## blasto:mysql

Read and change rows in MySQL, or through a REST gateway.

Guide: `docs/language/mysql.md`

| Function | Result | What it does |
| --- | --- | --- |
| `query(sql: string, params?: string): string` | `string` | Run a statement and return every row as a JSON list of objects. |
| `queryOne(sql: string, params?: string): string` | `string` | Return the first row as a JSON object. Fail if there is none. |
| `execute(sql: string, params?: string): string` | `string` | Run a change and return how many rows changed, as text. |

## blasto:mongodb

Read and change documents in MongoDB.

Guide: `docs/language/mongodb.md`

| Function | Result | What it does |
| --- | --- | --- |
| `find(collection: string, filter?: string): string` | `string` | Return every matching document as a JSON list. |
| `findOne(collection: string, filter?: string): string` | `string` | Return the first matching document as JSON. Fail if there is none. |
| `insertOne(collection: string, document: string): string` | `string` | Insert one document and return its ID. |
| `updateOne(collection: string, filter: string, update: string): string` | `string` | Update the first match and return how many documents changed. |
| `deleteOne(collection: string, filter: string): string` | `string` | Delete the first match and return how many documents were removed. |

## blasto:redis

Save small pieces of text under a name, or use Workers KV.

Guide: `docs/language/redis.md`

| Function | Result | What it does |
| --- | --- | --- |
| `get(key: string): string` | `string` | Read the text saved under a key. Fail if there is none. |
| `set(key: string, value: string): string` | `string` | Save text under a key. Replace any older value. |
| `del(key: string): string` | `string` | Remove a key and return how many keys were removed. |
| `exists(key: string): string` | `string` | Return 1 if the key has a value and 0 if not. |
| `incr(key: string): string` | `string` | Add one to a stored number and return the new value. Native programs and servers only. |

## blasto:memcached

Keep text for a short time so a program can reuse it.

Guide: `docs/language/memcached.md`

| Function | Result | What it does |
| --- | --- | --- |
| `get(key: string): string` | `string` | Read the text saved under a key. Fail if there is none. |
| `set(key: string, value: string): string` | `string` | Save text under a key. Replace any older value. |
| `del(key: string): string` | `string` | Remove a key and return how many keys were removed. |
| `incr(key: string): string` | `string` | Add one to a stored number and return the new value. |

## blasto:kafka

Send and read messages on a Kafka topic.

Guide: `docs/language/kafka.md`

| Function | Result | What it does |
| --- | --- | --- |
| `produce(topic: string, message: string): string` | `string` | Send a message to a topic and return OK. |
| `consume(topic: string): string` | `string` | Read waiting messages from a topic as a JSON list. |

## blasto:rabbitmq

Publish and read messages on a RabbitMQ queue.

Guide: `docs/language/rabbitmq.md`

| Function | Result | What it does |
| --- | --- | --- |
| `publish(queue: string, message: string): string` | `string` | Send a message to a queue and return OK. |
| `get(queue: string): string` | `string` | Read one waiting message from a queue. |

## blasto:sqs

Send, receive and delete messages on Amazon SQS.

Guide: `docs/language/sqs.md`

| Function | Result | What it does |
| --- | --- | --- |
| `send(queueUrl: string, message: string): string` | `string` | Send a message to SQS and return the reply. |
| `receive(queueUrl: string): string` | `string` | Read waiting messages from a queue. |
| `delete(queueUrl: string, receipt: string): string` | `string` | Delete a received message with its receipt handle. |

## blasto:aws

Save files in S3, send messages with SQS and read secrets on AWS.

Guide: `docs/language/aws.md`

| Function | Result | What it does |
| --- | --- | --- |
| `s3Get(bucket: string, key: string): string` | `string` | Read a text file from S3. Fail if there is none. |
| `s3Put(bucket: string, key: string, body: string): string` | `string` | Save text in S3. Replace an older file with the same key. |
| `s3Delete(bucket: string, key: string): string` | `string` | Delete an S3 object. Succeed even if it was already gone. |
| `sqsSend(queueUrl: string, message: string): string` | `string` | Send a message to SQS and return the message ID. |
| `getSecret(secretId: string): string` | `string` | Read the current value of an AWS secret. |

## blasto:gcp

Save files, send messages and read secrets on Google Cloud.

Guide: `docs/language/gcp.md`

| Function | Result | What it does |
| --- | --- | --- |
| `storageGet(bucket: string, object: string): string` | `string` | Read a text object from Cloud Storage. Fail if there is none. |
| `storagePut(bucket: string, object: string, body: string): string` | `string` | Save text in Cloud Storage. Replace an older object with the same name. |
| `storageDelete(bucket: string, object: string): string` | `string` | Delete a Cloud Storage object. Fail if there is none. |
| `pubsubPublish(topic: string, message: string): string` | `string` | Publish a message and return its ID. |
| `getSecret(name: string): string` | `string` | Read the latest value of a Google Cloud secret. |

## blasto:azure

Save files, send messages and read secrets on Azure.

Guide: `docs/language/azure.md`

| Function | Result | What it does |
| --- | --- | --- |
| `blobGet(container: string, blob: string): string` | `string` | Read a text blob. Fail if there is none. |
| `blobPut(container: string, blob: string, body: string): string` | `string` | Save a text blob. Replace an older file with the same name. |
| `blobDelete(container: string, blob: string): string` | `string` | Delete a blob. Fail if there is none. |
| `queueSend(queue: string, message: string): string` | `string` | Send a queue message and return its ID. |
| `getSecret(secretName: string): string` | `string` | Read the current value of a Key Vault secret. |

## blasto:digitalocean

Save files in Spaces and call the DigitalOcean API.

Guide: `docs/language/digitalocean.md`

| Function | Result | What it does |
| --- | --- | --- |
| `spacesGet(bucket: string, key: string): string` | `string` | Read a text file from Spaces. Fail if there is none. |
| `spacesPut(bucket: string, key: string, body: string): string` | `string` | Save text in Spaces. Replace an older file with the same key. |
| `spacesDelete(bucket: string, key: string): string` | `string` | Delete a Spaces object. Succeed even if it was already gone. |
| `apiGet(path: string): string` | `string` | Call the DigitalOcean API with GET and return the reply as text. |
| `apiPost(path: string, bodyJson: string): string` | `string` | Call the DigitalOcean API with POST. Return OK if the reply is empty. |
| `apiDelete(path: string): string` | `string` | Call the DigitalOcean API with DELETE. Return OK if the reply is empty. |

## blasto:cloudflare

Save files in R2, save text in Workers KV and call the Cloudflare API.

Guide: `docs/language/cloudflare.md`

| Function | Result | What it does |
| --- | --- | --- |
| `r2Get(key: string): string` | `string` | Read a text file from R2. Fail if there is none. |
| `r2Put(key: string, body: string): string` | `string` | Save text in R2. Replace an older file with the same key. |
| `r2Delete(key: string): string` | `string` | Delete an R2 object. Succeed even if it was already gone. |
| `kvGet(key: string): string` | `string` | Read text from Workers KV. Fail if there is none. |
| `kvPut(key: string, value: string): string` | `string` | Save text in Workers KV. Replace any older value. |
| `kvDelete(key: string): string` | `string` | Delete a KV key. Succeed even if nothing was saved. |
| `apiGet(path: string): string` | `string` | Call the Cloudflare API with GET and return the reply as text. |
| `apiPost(path: string, bodyJson: string): string` | `string` | Call the Cloudflare API with POST. Return OK if the reply is empty. |

## blasto:bunny

Save text files in Bunny Storage and clear the delivery cache.

Guide: `docs/language/bunny.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getFile(path: string): string` | `string` | Read a text file from Bunny Storage. Fail if there is none. |
| `putFile(path: string, body: string): string` | `string` | Save a text file. Replace an older file and create missing folders. |
| `deleteFile(path: string): string` | `string` | Delete a file. If the path is a folder, delete everything in it. |
| `listFiles(folderPath: string): string` | `string` | List a folder as JSON with the name and type of each entry. |
| `purgeCache(url: string): string` | `string` | Drop saved copies of one web address from the CDN. |

## blasto:dropbox

Save, read and list text files in Dropbox.

Guide: `docs/language/dropbox.md`

| Function | Result | What it does |
| --- | --- | --- |
| `download(path: string): string` | `string` | Read a text file from Dropbox. Fail if there is none. |
| `upload(path: string, body: string): string` | `string` | Save a text file. Replace an older file and create missing folders. |
| `deleteFile(path: string): string` | `string` | Delete a file. If the path is a folder, delete everything in it. |
| `listFolder(path: string): string` | `string` | List a folder as JSON with the name, path and type of each entry. |

## blasto:gdrive

Save, read and find text files in Google Drive.

Guide: `docs/language/gdrive.md`

| Function | Result | What it does |
| --- | --- | --- |
| `download(fileId: string): string` | `string` | Read a text file from Google Drive by ID. |
| `upload(name: string, body: string): string` | `string` | Create a text file in the top folder and return its ID. |
| `deleteFile(fileId: string): string` | `string` | Delete a file permanently. A folder ID deletes the files in it too. |
| `listFiles(query: string): string` | `string` | Find files and return JSON with the id, name and mimeType of each. |

## blasto:supabase

Read and change tables through the Supabase REST API.

Guide: `docs/language/supabase.md`

| Function | Result | What it does |
| --- | --- | --- |
| `select(table: string, query: string): string` | `string` | Read rows from a table with a PostgREST query. |
| `insert(table: string, row: string): string` | `string` | Insert one JSON row into a table. |
| `update(table: string, query: string, row: string): string` | `string` | Change matching rows with a JSON object. |
| `remove(table: string, query: string): string` | `string` | Delete matching rows from a table. |

## blasto:firebase

Read and change documents through the Firebase REST API.

Guide: `docs/language/firebase.md`

| Function | Result | What it does |
| --- | --- | --- |
| `get(path: string): string` | `string` | Read the JSON saved at a path. |
| `set(path: string, document: string): string` | `string` | Save JSON at a path. Replace any older value. |
| `remove(path: string): string` | `string` | Delete the value at a path. |

## blasto:auth0

Look up and create users through the Auth0 API.

Guide: `docs/language/auth0.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getUser(id: string): string` | `string` | Read one user by ID. |
| `createUser(body: string): string` | `string` | Create a user from JSON. |
| `listUsers(query: string): string` | `string` | List users with a query string. |

## blasto:clerk

Look up and create users through the Clerk API.

Guide: `docs/language/clerk.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getUser(id: string): string` | `string` | Read one user by ID. |
| `listUsers(query: string): string` | `string` | List users with a query string. |
| `createUser(body: string): string` | `string` | Create a user from JSON. |

## blasto:s3

Save, read and delete files in Amazon S3.

Guide: `docs/language/s3.md`

| Function | Result | What it does |
| --- | --- | --- |
| `get(bucket: string, key: string): string` | `string` | Read a text file from S3. Fail if there is none. |
| `put(bucket: string, key: string, body: string): string` | `string` | Save text in S3. Replace an older file with the same key. |
| `delete(bucket: string, key: string): string` | `string` | Delete an S3 object. Succeed even if it was already gone. |

## blasto:r2

Save, read and delete files in Cloudflare R2.

Guide: `docs/language/r2.md`

| Function | Result | What it does |
| --- | --- | --- |
| `get(key: string): string` | `string` | Read a text file from R2. Fail if there is none. |
| `put(key: string, body: string): string` | `string` | Save text in R2. Replace an older file with the same key. |
| `delete(key: string): string` | `string` | Delete an R2 object. |

## blasto:datadog

Send metrics, logs and events to Datadog.

Guide: `docs/language/datadog.md`

| Function | Result | What it does |
| --- | --- | --- |
| `metric(name: string, value: string): string` | `string` | Send one metric value. |
| `log(message: string): string` | `string` | Send one log message. |
| `event(title: string, text: string): string` | `string` | Send one event with a title and text. |

## blasto:sentry

Send error reports to Sentry.

Guide: `docs/language/sentry.md`

| Function | Result | What it does |
| --- | --- | --- |
| `capture(message: string): string` | `string` | Send one error message. |
| `event(body: string): string` | `string` | Send one JSON event. |

## blasto:pagerduty

Open, acknowledge and resolve PagerDuty alerts.

Guide: `docs/language/pagerduty.md`

| Function | Result | What it does |
| --- | --- | --- |
| `trigger(summary: string): string` | `string` | Open an alert with a short summary. |
| `resolve(dedupKey: string): string` | `string` | Resolve an alert with its dedup key. |
| `acknowledge(dedupKey: string): string` | `string` | Acknowledge an alert with its dedup key. |

## blasto:appstore

Call the App Store from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getTransaction(id: string): string` | `string` | Read transaction on the App Store and return the reply as text. |
| `getTransactionHistory(id: string): string` | `string` | Read transaction history on the App Store and return the reply as text. |
| `getSubscriptionStatuses(id: string): string` | `string` | Read subscription statuses on the App Store and return the reply as text. |
| `lookupOrder(id: string): string` | `string` | Look up order on the App Store and return the reply as text. |

## blasto:apns

Call Apple Push Notification service from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `send(id: string, json: string): string` | `string` | Send items on Apple Push Notification service and return the reply as text. |

## blasto:applepay

Call Apple Pay from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `startSession(json: string): string` | `string` | Start session on Apple Pay and return the reply as text. |

## blasto:cloudkit

Call CloudKit from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `queryRecords(id: string, json: string): string` | `string` | Call queryRecords on CloudKit and return the reply as text. |
| `lookupRecords(id: string, json: string): string` | `string` | Look up records on CloudKit and return the reply as text. |
| `modifyRecords(id: string, json: string): string` | `string` | Change records on CloudKit and return the reply as text. |

## blasto:quickbooks

Call QuickBooks from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getCompany(id: string): string` | `string` | Read company on QuickBooks and return the reply as text. |
| `getInvoice(companyId: string, id: string): string` | `string` | Read invoice on QuickBooks and return the reply as text. |
| `createInvoice(id: string, json: string): string` | `string` | Create invoice on QuickBooks and return the reply as text. |
| `query(id: string, query: string): string` | `string` | Run a query on QuickBooks and return the reply as text. |

## blasto:xero

Call Xero from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getOrganisation(): string` | `string` | Read organisation on Xero and return the reply as text. |
| `getInvoices(): string` | `string` | Read invoices on Xero and return the reply as text. |
| `createInvoice(json: string): string` | `string` | Create invoice on Xero and return the reply as text. |
| `getContacts(): string` | `string` | Read contacts on Xero and return the reply as text. |

## blasto:plaid

Call Plaid from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `createLinkToken(json: string): string` | `string` | Create link token on Plaid and return the reply as text. |
| `exchangePublicToken(json: string): string` | `string` | Exchange public token on Plaid and return the reply as text. |
| `getAccounts(json: string): string` | `string` | Read accounts on Plaid and return the reply as text. |
| `getTransactions(json: string): string` | `string` | Read transactions on Plaid and return the reply as text. |

## blasto:coinbase

Call Coinbase from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getAccounts(): string` | `string` | Read accounts on Coinbase and return the reply as text. |
| `getAccount(id: string): string` | `string` | Read account on Coinbase and return the reply as text. |
| `sendMoney(id: string, json: string): string` | `string` | Send money on Coinbase and return the reply as text. |
| `getExchangeRates(): string` | `string` | Read exchange rates on Coinbase and return the reply as text. |

## blasto:zendesk

Call Zendesk from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getTicket(id: string): string` | `string` | Read ticket on Zendesk and return the reply as text. |
| `createTicket(json: string): string` | `string` | Create ticket on Zendesk and return the reply as text. |
| `listTickets(): string` | `string` | List tickets on Zendesk and return the reply as text. |
| `updateTicket(id: string, json: string): string` | `string` | Change ticket on Zendesk and return the reply as text. |

## blasto:intercom

Call Intercom from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getContact(id: string): string` | `string` | Read contact on Intercom and return the reply as text. |
| `createContact(json: string): string` | `string` | Create contact on Intercom and return the reply as text. |
| `listConversations(): string` | `string` | List conversations on Intercom and return the reply as text. |
| `reply(id: string, json: string): string` | `string` | Reply with items on Intercom and return the reply as text. |

## blasto:freshdesk

Call Freshdesk from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getTicket(id: string): string` | `string` | Read ticket on Freshdesk and return the reply as text. |
| `createTicket(json: string): string` | `string` | Create ticket on Freshdesk and return the reply as text. |
| `listTickets(): string` | `string` | List tickets on Freshdesk and return the reply as text. |
| `updateTicket(id: string, json: string): string` | `string` | Change ticket on Freshdesk and return the reply as text. |

## blasto:shippo

Call Shippo from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `createShipment(json: string): string` | `string` | Create shipment on Shippo and return the reply as text. |
| `getRates(id: string): string` | `string` | Read rates on Shippo and return the reply as text. |
| `createTransaction(json: string): string` | `string` | Create transaction on Shippo and return the reply as text. |
| `getTracking(id: string, id2: string): string` | `string` | Read tracking on Shippo and return the reply as text. |

## blasto:easypost

Call EasyPost from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `createShipment(json: string): string` | `string` | Create shipment on EasyPost and return the reply as text. |
| `buyShipment(id: string, json: string): string` | `string` | Buy shipment on EasyPost and return the reply as text. |
| `getTracker(id: string): string` | `string` | Read tracker on EasyPost and return the reply as text. |
| `createTracker(json: string): string` | `string` | Create tracker on EasyPost and return the reply as text. |

## blasto:ups

Call UPS from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `track(id: string): string` | `string` | Track items on UPS and return the reply as text. |
| `rate(json: string): string` | `string` | Get rates for items on UPS and return the reply as text. |
| `ship(json: string): string` | `string` | Ship items on UPS and return the reply as text. |

## blasto:fedex

Call FedEx from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `track(json: string): string` | `string` | Track items on FedEx and return the reply as text. |
| `rate(json: string): string` | `string` | Get rates for items on FedEx and return the reply as text. |
| `ship(json: string): string` | `string` | Ship items on FedEx and return the reply as text. |

## blasto:usps

Call USPS from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `track(id: string): string` | `string` | Track items on USPS and return the reply as text. |
| `rate(json: string): string` | `string` | Get rates for items on USPS and return the reply as text. |
| `createLabel(json: string): string` | `string` | Create label on USPS and return the reply as text. |

## blasto:mux

Call Mux from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `createAsset(json: string): string` | `string` | Create asset on Mux and return the reply as text. |
| `getAsset(id: string): string` | `string` | Read asset on Mux and return the reply as text. |
| `createLiveStream(json: string): string` | `string` | Create live stream on Mux and return the reply as text. |
| `getLiveStream(id: string): string` | `string` | Read live stream on Mux and return the reply as text. |

## blasto:cloudinary

Call Cloudinary from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `upload(id: string, json: string): string` | `string` | Upload items on Cloudinary and return the reply as text. |
| `getResource(id: string, id2: string): string` | `string` | Read resource on Cloudinary and return the reply as text. |
| `deleteResource(id: string, id2: string, json: string): string` | `string` | Delete resource on Cloudinary and return the reply as text. |

## blasto:elevenlabs

Call ElevenLabs from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `textToSpeech(id: string, json: string): string` | `string` | Turn text into speech with ElevenLabs and return the audio as base64. |
| `listVoices(): string` | `string` | List voices on ElevenLabs and return the reply as text. |
| `getVoice(id: string): string` | `string` | Read voice on ElevenLabs and return the reply as text. |

## blasto:spotify

Call Spotify from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getTrack(id: string): string` | `string` | Read track on Spotify and return the reply as text. |
| `search(q: string): string` | `string` | Search Spotify and return the reply as text. |
| `getPlaylist(id: string): string` | `string` | Read playlist on Spotify and return the reply as text. |
| `getMe(): string` | `string` | Read the signed-in Spotify account. |

## blasto:figma

Call Figma from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getFile(id: string): string` | `string` | Read file on Figma and return the reply as text. |
| `getFileNodes(id: string, ids: string): string` | `string` | Read file nodes on Figma and return the reply as text. |
| `getComments(id: string): string` | `string` | Read comments on Figma and return the reply as text. |
| `postComment(id: string, json: string): string` | `string` | Post comment on Figma and return the reply as text. |

## blasto:gmaps

Call Google Maps from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `geocode(address: string): string` | `string` | Look up items on Google Maps and return the reply as text. |
| `reverseGeocode(latlng: string): string` | `string` | Look up the address of a map point with Google Maps and return the reply as text. |
| `directions(origin: string, destination: string): string` | `string` | Call directions on Google Maps and return the reply as text. |
| `distanceMatrix(origins: string, destinations: string): string` | `string` | Call distanceMatrix on Google Maps and return the reply as text. |

## blasto:mapbox

Call Mapbox from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `geocode(id: string): string` | `string` | Look up items on Mapbox and return the reply as text. |
| `reverseGeocode(id: string): string` | `string` | Look up the address of a map point with Mapbox and return the reply as text. |
| `directions(id: string): string` | `string` | Call directions on Mapbox and return the reply as text. |

## blasto:openweather

Call OpenWeather from a Blasto program.

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `current(q: string): string` | `string` | Read the current weather from OpenWeather and return the reply as text. |
| `forecast(q: string): string` | `string` | Read the weather forecast from OpenWeather and return the reply as text. |
| `geocode(q: string): string` | `string` | Look up items on OpenWeather and return the reply as text. |

## blasto:stripe

Create customers, take card payments and refund a charge with Stripe.

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `createCustomer(fieldsJson: string): string` | `string` | Create a Stripe customer from a JSON object of fields. |
| `getCustomer(id: string): string` | `string` | Read a Stripe customer by ID. |
| `createPaymentIntent(fieldsJson: string): string` | `string` | Create a Stripe payment from a JSON object of fields. |
| `getPaymentIntent(id: string): string` | `string` | Read a Stripe payment by ID. |
| `createRefund(fieldsJson: string): string` | `string` | Refund a Stripe payment from a JSON object of fields. |

## blasto:slack

Post, update and read messages in Slack.

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `postMessage(channel: string, text: string): string` | `string` | Post a message to a Slack channel. |
| `updateMessage(channel: string, ts: string, text: string): string` | `string` | Change a Slack message. |
| `listChannels(): string` | `string` | List Slack channels as JSON. |
| `getUser(id: string): string` | `string` | Read a Slack user by ID. |

## blasto:twilio

Send a text message and read Twilio replies.

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `sendSms(to: string, from: string, body: string): string` | `string` | Send a text message with Twilio. |
| `getMessage(sid: string): string` | `string` | Read a Twilio message by SID. |
| `listMessages(): string` | `string` | List recent Twilio messages as JSON. |

## blasto:sendgrid

Send an email with SendGrid.

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `sendEmail(mailJson: string): string` | `string` | Send an email with SendGrid from a JSON body. |

## blasto:resend

Send an email with Resend and read the saved message.

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `sendEmail(mailJson: string): string` | `string` | Send an email with Resend from a JSON body. |
| `getEmail(id: string): string` | `string` | Read a Resend email by ID. |

## blasto:discord

Send, edit and delete messages in Discord.

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `sendMessage(channelId: string, content: string): string` | `string` | Post a message to a Discord channel. |
| `getChannel(channelId: string): string` | `string` | Read a Discord channel by ID. |
| `editMessage(channelId: string, messageId: string, content: string): string` | `string` | Change a Discord message. |
| `deleteMessage(channelId: string, messageId: string): string` | `string` | Delete a Discord message. |
| `getMe(): string` | `string` | Read the Discord bot that owns the token. |

## blasto:openai

Ask OpenAI for a chat reply, embeddings or the model list.

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `chat(bodyJson: string): string` | `string` | Send a chat request to OpenAI as JSON. |
| `embeddings(bodyJson: string): string` | `string` | Ask OpenAI for embeddings from a JSON body. |
| `listModels(): string` | `string` | List OpenAI models as JSON. |

## blasto:anthropic

Ask Anthropic for a message reply.

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `messages(bodyJson: string): string` | `string` | Send a message request to Anthropic as JSON. |

## blasto:xai

Ask xAI for a chat reply or the model list.

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `chat(bodyJson: string): string` | `string` | Send a chat request to xAI as JSON. |
| `listModels(): string` | `string` | List xAI models as JSON. |

## blasto:github

Read a GitHub repository, issues, pull requests and users.

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getRepo(owner: string, repo: string): string` | `string` | Read a GitHub repository. |
| `listIssues(owner: string, repo: string): string` | `string` | List issues in a GitHub repository. |
| `createIssue(owner: string, repo: string, issueJson: string): string` | `string` | Create a GitHub issue from a JSON body. |
| `getUser(login: string): string` | `string` | Read a GitHub user by login. |
| `listPulls(owner: string, repo: string): string` | `string` | List pull requests in a GitHub repository. |

## blasto:linear

Query Linear and create or read an issue.

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `query(bodyJson: string): string` | `string` | Send a GraphQL request to Linear as JSON. |
| `createIssue(issueJson: string): string` | `string` | Create a Linear issue from a JSON body. |
| `getIssue(id: string): string` | `string` | Read a Linear issue by ID. |

## blasto:notion

Read, search and create Notion pages.

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getPage(id: string): string` | `string` | Read a Notion page by ID. |
| `queryDatabase(id: string, bodyJson: string): string` | `string` | Query a Notion database with a JSON body. |
| `createPage(bodyJson: string): string` | `string` | Create a Notion page from a JSON body. |
| `search(bodyJson: string): string` | `string` | Search Notion with a JSON body. |

## blasto:hubspot

Read, create and update HubSpot contacts.

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getContact(id: string): string` | `string` | Read a HubSpot contact by ID. |
| `createContact(bodyJson: string): string` | `string` | Create a HubSpot contact from a JSON body. |
| `updateContact(id: string, bodyJson: string): string` | `string` | Update a HubSpot contact from a JSON body. |
| `listContacts(): string` | `string` | List HubSpot contacts as JSON. |

## blasto:salesforce

Query Salesforce and read, create or update a record.

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `query(soql: string): string` | `string` | Run a Salesforce SOQL query. |
| `getRecord(sobject: string, id: string): string` | `string` | Read a Salesforce record by type and ID. |
| `createRecord(sobject: string, bodyJson: string): string` | `string` | Create a Salesforce record from a JSON body. |
| `updateRecord(sobject: string, id: string, bodyJson: string): string` | `string` | Update a Salesforce record from a JSON body. |

## blasto:fs

Read and save files on the computer that runs the program.

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `readText(path: string): string` | `string` | Read a UTF-8 file. Fail if it is missing, too large or not text. |
| `writeText(path: string, content: string): string` | `string` | Replace a file or create a new one. Return OK. |
| `appendText(path: string, content: string): string` | `string` | Add text to the end of a file or create a new one. Return OK. |
| `exists(path: string): boolean` | `boolean` | Return true if a file or folder has this path. |
| `removeFile(path: string): string` | `string` | Delete a file. Folders stay. Return OK. |
| `createDir(path: string): string` | `string` | Create a folder and any missing parents. An existing folder is fine. |
| `listDir(path: string): string` | `string` | Return a JSON array of names in a folder, in order. |

## blasto:path

Join, split and tidy file paths as text.

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `join(base: string, child: string): string` | `string` | Join a folder and a child path. |
| `dirname(path: string): string` | `string` | Return the folder part of a path. |
| `basename(path: string): string` | `string` | Return the last name in a path. |
| `extension(path: string): string` | `string` | Return the file extension without the dot. |
| `normalize(path: string): string` | `string` | Remove . and .. from a path. |

## blasto:env

Read settings from the environment or a Worker's variables.

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `get(name: string): string` | `string` | Read an environment variable. Fail if it is not set. |
| `has(name: string): boolean` | `boolean` | Return true if the variable is set. |
| `currentDir(): string` | `string` | Return the folder where the program runs. Native programs and servers only. |

## blasto:time

Read the clock, write dates and pause for a short time.

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `nowIso(): string` | `string` | Return the current UTC time as ISO text. |
| `nowUnixMs(): string` | `string` | Return the current time in milliseconds since 1970, as text. |
| `formatUtc(unixMs: string, pattern: string): string` | `string` | Write a Unix millisecond time with a UTC pattern. |
| `parseIso(isoText: string): string` | `string` | Turn an ISO date or time into milliseconds, as text. |
| `sleepMs(ms: string): string` | `string` | Pause, then return OK. ms is a u32. |

## blasto:json

Find a value in JSON text and tidy the text.

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `get(jsonText: string, pointer: string): string` | `string` | Read one value from JSON with a pointer such as /items/0/name. |
| `pretty(jsonText: string): string` | `string` | Write JSON on many lines so it is easy to read. |
| `minify(jsonText: string): string` | `string` | Write JSON without extra spaces. |
| `validate(jsonText: string): boolean` | `boolean` | Return true if the text is valid JSON. |

## blasto:regex

Find and replace text with a pattern.

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `isMatch(pattern: string, text: string): boolean` | `boolean` | Return true if any part of the text matches the pattern. |
| `find(pattern: string, text: string): string` | `string` | Return the first match. Fail if there is none. |
| `replaceAll(pattern: string, text: string, replacement: string): string` | `string` | Replace every match. $1 to $9 stand for groups. |

## blasto:url

Take a web address apart or build one.

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `parse(urlText: string): string` | `string` | Split a web address into a JSON object of parts. |
| `encode(text: string): string` | `string` | Encode text for use in a URL. |
| `decode(text: string): string` | `string` | Decode URL text. |
| `join(base: string, relative: string): string` | `string` | Resolve a relative address against a base URL. |

## blasto:compress

Make long text smaller with gzip.

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `gzip(text: string): string` | `string` | Pack text with gzip and return base64. |
| `gunzip(base64Data: string): string` | `string` | Unpack gzip data from base64. |

## blasto:process

Read arguments, run another program and set the exit code.

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `args(): string` | `string` | Return the program arguments as a JSON array. The program name is omitted. |
| `run(program: string, argsJson: string): string` | `string` | Run another program and return JSON with code, stdout and stderr. |
| `exit(code: string): void` | `void` | End a command-line program with a u32 code from 0 to 255. |

## blasto:sync

Keep values that every part of a running program can share.

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `set(name: string, value: string): string` | `string` | Save a shared value. Replace an older value. Return OK. |
| `get(name: string): string` | `string` | Read a shared value. Fail if there is none. |
| `has(name: string): boolean` | `boolean` | Return true if a shared value has this name. |
| `remove(name: string): string` | `string` | Remove a shared value. Succeed even if it was already gone. |
| `add(name: string, amount: string): string` | `string` | Add an i64 amount to a stored number and return the new total. |
| `swap(name: string, value: string): string` | `string` | Replace a shared value and return the previous text, or empty text. |

## blasto:crypto

Hash, lock, sign and encode text, and make random values.

Guide: `docs/language/crypto.md`

| Function | Result | What it does |
| --- | --- | --- |
| `sha256(text: string): string` | `string` | Return a SHA-256 fingerprint as 64 lowercase hex digits. |
| `sha512(text: string): string` | `string` | Return a SHA-512 fingerprint as 128 lowercase hex digits. |
| `hmacSha256(text: string): string` | `string` | Return an HMAC-SHA256 code as 64 lowercase hex digits. |
| `verifyHmacSha256(text: string, macHex: string): boolean` | `boolean` | Return true if the HMAC matches and false if not. |
| `encrypt(plaintext: string): string` | `string` | Lock text with AES-GCM and return base64. |
| `decrypt(encrypted: string): string` | `string` | Open text locked by encrypt. Fail if the text or key is wrong. |
| `hashPassword(password: string): string` | `string` | Return an Argon2id password hash. Native programs and servers only. |
| `verifyPassword(password: string, hash: string): boolean` | `boolean` | Return true if the password matches the saved hash. Native programs and servers only. |
| `randomBytes(count: u32): string` | `string` | Return random bytes as lowercase hex, two digits for each byte. |
| `randomUuid(): string` | `string` | Return a random version 4 ID. |
| `base64Encode(text: string): string` | `string` | Encode text as base64. |
| `base64Decode(encoded: string): string` | `string` | Decode base64 text. |
| `base64UrlEncode(text: string): string` | `string` | Encode text as web-safe base64. |
| `base64UrlDecode(encoded: string): string` | `string` | Decode web-safe base64 text. |
| `hexEncode(text: string): string` | `string` | Encode text as lowercase hex. |
| `hexDecode(encoded: string): string` | `string` | Decode hex text. |

## blasto:csv

Read and write rows for a spreadsheet.

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `parse(csvText: string): string` | `string` | Read CSV text and return a JSON list of rows, where every cell is text. |
| `parseRecords(csvText: string): string` | `string` | Read CSV text whose first row names the columns and return a JSON list of objects. |
| `stringify(jsonText: string): string` | `string` | Turn a JSON list of rows into CSV text. |
| `stringifyRecords(jsonText: string): string` | `string` | Turn a JSON list of objects into CSV text, with their names in the first row. |

## blasto:yaml

Read and write YAML settings as JSON text.

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `parse(yamlText: string): string` | `string` | Read YAML text and return it as JSON text. |
| `stringify(jsonText: string): string` | `string` | Turn JSON text into YAML text. |

## blasto:toml

Read and write TOML settings as JSON text.

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `parse(tomlText: string): string` | `string` | Read TOML text and return it as JSON text. |
| `stringify(jsonText: string): string` | `string` | Turn JSON text into TOML text. |

