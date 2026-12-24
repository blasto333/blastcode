# Standard library

Generated from `blasto 0.7.0` with `blasto doc --stdlib`.

## blasto:http

Send requests to web services and return the reply as text.

Example: `get("https://example.com/menu.txt")`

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

Example: `query("SELECT name FROM drinks", "[]")`

Guide: `docs/language/sql.md`

| Function | Result | What it does |
| --- | --- | --- |
| `query(sql: string, params?: string): string` | `string` | Run a statement and return every row as a JSON list of objects. |
| `queryOne(sql: string, params?: string): string` | `string` | Return the first row as a JSON object. Fail if there is none. |
| `execute(sql: string, params?: string): string` | `string` | Run a change and return how many rows changed, as text. |
| `transaction(statements: string): string` | `string` | Run a list of statements together. Return how many rows each one changed. |

## blasto:postgres

Read and change rows in PostgreSQL, or through a REST gateway.

Example: `query("SELECT name FROM drinks")`

Guide: `docs/language/postgres.md`

| Function | Result | What it does |
| --- | --- | --- |
| `query(sql: string, params?: string): string` | `string` | Run a statement and return every row as a JSON list of objects. |
| `queryOne(sql: string, params?: string): string` | `string` | Return the first row as a JSON object. Fail if there is none. |
| `execute(sql: string, params?: string): string` | `string` | Run a change and return how many rows changed, as text. |

## blasto:mysql

Read and change rows in MySQL, or through a REST gateway.

Example: `query("SELECT name FROM drinks")`

Guide: `docs/language/mysql.md`

| Function | Result | What it does |
| --- | --- | --- |
| `query(sql: string, params?: string): string` | `string` | Run a statement and return every row as a JSON list of objects. |
| `queryOne(sql: string, params?: string): string` | `string` | Return the first row as a JSON object. Fail if there is none. |
| `execute(sql: string, params?: string): string` | `string` | Run a change and return how many rows changed, as text. |

## blasto:mongodb

Read and change documents in MongoDB.

Example: `find("drinks")`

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

Example: `get("drink")`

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

Example: `get("drink")`

Guide: `docs/language/memcached.md`

| Function | Result | What it does |
| --- | --- | --- |
| `get(key: string): string` | `string` | Read the text saved under a key. Fail if there is none. |
| `set(key: string, value: string): string` | `string` | Save text under a key. Replace any older value. |
| `del(key: string): string` | `string` | Remove a key and return how many keys were removed. |
| `incr(key: string): string` | `string` | Add one to a stored number and return the new value. |

## blasto:kafka

Send and read messages on a Kafka topic.

Example: `produce("orders", "Tea")`

Guide: `docs/language/kafka.md`

| Function | Result | What it does |
| --- | --- | --- |
| `produce(topic: string, message: string): string` | `string` | Send a message to a topic and return OK. |
| `consume(topic: string): string` | `string` | Read waiting messages from a topic as a JSON list. |

## blasto:rabbitmq

Publish and read messages on a RabbitMQ queue.

Example: `publish("orders", "Tea")`

Guide: `docs/language/rabbitmq.md`

| Function | Result | What it does |
| --- | --- | --- |
| `publish(queue: string, message: string): string` | `string` | Send a message to a queue and return OK. |
| `get(queue: string): string` | `string` | Read one waiting message from a queue. |

## blasto:sqs

Send, receive and delete messages on Amazon SQS.

Example: `send("https://sqs.example/queue", "Tea")`

Guide: `docs/language/sqs.md`

| Function | Result | What it does |
| --- | --- | --- |
| `send(queueUrl: string, message: string): string` | `string` | Send a message to SQS and return the reply. |
| `receive(queueUrl: string): string` | `string` | Read waiting messages from a queue. |
| `delete(queueUrl: string, receipt: string): string` | `string` | Delete a received message with its receipt handle. |

## blasto:aws

Save files in S3, send messages with SQS and read secrets on AWS.

Example: `s3Get("cafe", "menu.txt")`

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

Example: `storageGet("cafe", "menu.txt")`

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

Example: `blobGet("cafe", "menu.txt")`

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

Example: `spacesGet("cafe", "menu.txt")`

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

Example: `r2Get("menu.txt")`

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

Example: `getFile("menu.txt")`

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

Example: `download("/menu.txt")`

Guide: `docs/language/dropbox.md`

| Function | Result | What it does |
| --- | --- | --- |
| `download(path: string): string` | `string` | Read a text file from Dropbox. Fail if there is none. |
| `upload(path: string, body: string): string` | `string` | Save a text file. Replace an older file and create missing folders. |
| `deleteFile(path: string): string` | `string` | Delete a file. If the path is a folder, delete everything in it. |
| `listFolder(path: string): string` | `string` | List a folder as JSON with the name, path and type of each entry. |

## blasto:gdrive

Save, read and find text files in Google Drive.

Example: `download("file-id")`

Guide: `docs/language/gdrive.md`

| Function | Result | What it does |
| --- | --- | --- |
| `download(fileId: string): string` | `string` | Read a text file from Google Drive by ID. |
| `upload(name: string, body: string): string` | `string` | Create a text file in the top folder and return its ID. |
| `deleteFile(fileId: string): string` | `string` | Delete a file permanently. A folder ID deletes the files in it too. |
| `listFiles(query: string): string` | `string` | Find files and return JSON with the id, name and mimeType of each. |

## blasto:gmail

Read the café inbox, save a draft and send a reply from Gmail.

Example: `listMessages("tea")`

Guide: `docs/language/gmail.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listMessages(query: string): string` | `string` | List messages that match a search. |
| `listThreads(query: string): string` | `string` | List threads that match a search. |
| `getMessage(id: string): string` | `string` | Read one message, including its text. |
| `getAttachment(id: string, attachmentId: string): string` | `string` | Read one attachment as JSON with its bytes. |
| `listDrafts(): string` | `string` | List saved drafts. |
| `createDraft(json: string): string` | `string` | Save a draft from JSON with to, subject and body. |
| `updateDraft(id: string, json: string): string` | `string` | Replace a saved draft. |
| `deleteDraft(id: string): string` | `string` | Delete a saved draft. |
| `send(json: string): string` | `string` | Send a message. JSON can include a reply, a forward or attachments. |
| `sendDraft(id: string): string` | `string` | Send a saved draft. |
| `listLabels(): string` | `string` | List labels or folders. |
| `createLabel(name: string): string` | `string` | Create a label or folder. |
| `deleteLabel(id: string): string` | `string` | Delete a label or folder. |
| `addLabel(id: string, labelId: string): string` | `string` | Add a label or folder to a message. |
| `removeLabel(id: string, labelId: string): string` | `string` | Remove a label or folder from a message. |
| `markRead(id: string): string` | `string` | Mark a message as read. |
| `markUnread(id: string): string` | `string` | Mark a message as unread. |
| `archive(id: string): string` | `string` | Archive a message. |
| `trash(id: string): string` | `string` | Move a message to trash. |
| `deleteMessage(id: string): string` | `string` | Delete a message. |

## blasto:gdocs

Create a menu document and read its text back.

Example: `getDocument("doc-1")`

Guide: `docs/language/gdocs.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getDocument(id: string): string` | `string` | Read a document by ID. |
| `createDocument(json: string): string` | `string` | Create a document from JSON. |
| `updateDocument(id: string, json: string): string` | `string` | Update a document from JSON. |

## blasto:gsheets

Read and write the prices on a café spreadsheet.

Example: `getSpreadsheet("sheet-1")`

Guide: `docs/language/gsheets.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getSpreadsheet(id: string): string` | `string` | Read a spreadsheet by ID. |
| `getValues(id: string, range: string): string` | `string` | Read cells from a named range. |
| `updateValues(id: string, range: string, json: string): string` | `string` | Write cells in a named range. |
| `createSpreadsheet(json: string): string` | `string` | Create a spreadsheet from JSON. |

## blasto:gslides

Create a short slide deck for the daily specials.

Example: `getPresentation("deck-1")`

Guide: `docs/language/gslides.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getPresentation(id: string): string` | `string` | Read a slide deck by ID. |
| `createPresentation(json: string): string` | `string` | Create a slide deck from JSON. |
| `updatePresentation(id: string, json: string): string` | `string` | Update a slide deck from JSON. |

## blasto:gcalendar

List today's bookings and add a new one.

Example: `listEvents("today")`

Guide: `docs/language/gcalendar.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listEvents(query: string): string` | `string` | List events that match a search. |
| `getEvent(id: string): string` | `string` | Read one event by ID. |
| `createEvent(json: string): string` | `string` | Create an event from JSON. |
| `updateEvent(id: string, json: string): string` | `string` | Update an event from JSON. |
| `deleteEvent(id: string): string` | `string` | Delete an event. |

## blasto:gcontacts

Find a customer and save a new contact.

Example: `listContacts("Sam")`

Guide: `docs/language/gcontacts.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listContacts(query: string): string` | `string` | List contacts that match a search. |
| `getContact(id: string): string` | `string` | Read one contact by ID. |
| `createContact(json: string): string` | `string` | Create a contact from JSON. |
| `updateContact(id: string, json: string): string` | `string` | Update a contact from JSON. |
| `deleteContact(id: string): string` | `string` | Delete a contact. |

## blasto:outlook

Read the café inbox, save a draft and send a reply from Outlook.

Example: `listMessages("tea")`

Guide: `docs/language/outlook.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listMessages(query: string): string` | `string` | List messages that match a search. |
| `listThreads(query: string): string` | `string` | List threads that match a search. |
| `getMessage(id: string): string` | `string` | Read one message, including its text. |
| `getAttachment(id: string, attachmentId: string): string` | `string` | Read one attachment as JSON with its bytes. |
| `listDrafts(): string` | `string` | List saved drafts. |
| `createDraft(json: string): string` | `string` | Save a draft from JSON with to, subject and body. |
| `updateDraft(id: string, json: string): string` | `string` | Replace a saved draft. |
| `deleteDraft(id: string): string` | `string` | Delete a saved draft. |
| `send(json: string): string` | `string` | Send a message. JSON can include a reply, a forward or attachments. |
| `sendDraft(id: string): string` | `string` | Send a saved draft. |
| `listLabels(): string` | `string` | List labels or folders. |
| `createLabel(name: string): string` | `string` | Create a label or folder. |
| `deleteLabel(id: string): string` | `string` | Delete a label or folder. |
| `addLabel(id: string, labelId: string): string` | `string` | Add a label or folder to a message. |
| `removeLabel(id: string, labelId: string): string` | `string` | Remove a label or folder from a message. |
| `markRead(id: string): string` | `string` | Mark a message as read. |
| `markUnread(id: string): string` | `string` | Mark a message as unread. |
| `archive(id: string): string` | `string` | Archive a message. |
| `trash(id: string): string` | `string` | Move a message to trash. |
| `deleteMessage(id: string): string` | `string` | Delete a message. |

## blasto:onedrive

Save a menu file in OneDrive and read it back.

Example: `listFiles("/")`

Guide: `docs/language/onedrive.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listFiles(query: string): string` | `string` | List files in a folder. |
| `download(id: string): string` | `string` | Read a file as text or JSON. |
| `upload(name: string, body: string): string` | `string` | Save a file. Replace an older file with the same name. |
| `deleteFile(id: string): string` | `string` | Delete a file. |

## blasto:teams

List teams and send a short message to a channel.

Example: `listTeams()`

Guide: `docs/language/teams.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listTeams(): string` | `string` | List teams the account can see. |
| `listChannels(teamId: string): string` | `string` | List channels in a team. |
| `listMessages(teamId: string, channelId: string): string` | `string` | List messages in a channel. |
| `sendMessage(teamId: string, channelId: string, json: string): string` | `string` | Send a message to a channel. |

## blasto:mscalendar

List Outlook calendar events and add a booking.

Example: `listEvents("today")`

Guide: `docs/language/mscalendar.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listEvents(query: string): string` | `string` | List events that match a search. |
| `getEvent(id: string): string` | `string` | Read one event by ID. |
| `createEvent(json: string): string` | `string` | Create an event from JSON. |
| `updateEvent(id: string, json: string): string` | `string` | Update an event from JSON. |
| `deleteEvent(id: string): string` | `string` | Delete an event. |

## blasto:imap

Read a mailbox on an IMAP server, save a draft and move messages.

Example: `listMessages("tea")`

Guide: `docs/language/imap.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listMessages(query: string): string` | `string` | List messages that match a search. |
| `listThreads(query: string): string` | `string` | List threads that match a search. |
| `getMessage(id: string): string` | `string` | Read one message, including its text. |
| `getAttachment(id: string, attachmentId: string): string` | `string` | Read one attachment as JSON with its bytes. |
| `listDrafts(): string` | `string` | List saved drafts. |
| `createDraft(json: string): string` | `string` | Save a draft from JSON with to, subject and body. |
| `updateDraft(id: string, json: string): string` | `string` | Replace a saved draft. |
| `deleteDraft(id: string): string` | `string` | Delete a saved draft. |
| `send(json: string): string` | `string` | Send a message. JSON can include a reply, a forward or attachments. |
| `sendDraft(id: string): string` | `string` | Send a saved draft. |
| `listLabels(): string` | `string` | List labels or folders. |
| `createLabel(name: string): string` | `string` | Create a label or folder. |
| `deleteLabel(id: string): string` | `string` | Delete a label or folder. |
| `addLabel(id: string, labelId: string): string` | `string` | Add a label or folder to a message. |
| `removeLabel(id: string, labelId: string): string` | `string` | Remove a label or folder from a message. |
| `markRead(id: string): string` | `string` | Mark a message as read. |
| `markUnread(id: string): string` | `string` | Mark a message as unread. |
| `archive(id: string): string` | `string` | Archive a message. |
| `trash(id: string): string` | `string` | Move a message to trash. |
| `deleteMessage(id: string): string` | `string` | Delete a message. |

## blasto:smtp

Send a message, a reply or a forward through an SMTP server.

Example: `send("{\"to\":\"a@b.c\",\"subject\":\"Hi\",\"body\":\"Tea\"}")`

Guide: `docs/language/smtp.md`

| Function | Result | What it does |
| --- | --- | --- |
| `send(json: string): string` | `string` | Send a message. JSON needs to, subject and body. |
| `reply(json: string): string` | `string` | Send a reply. JSON also needs inReplyTo. |
| `forward(json: string): string` | `string` | Forward a message. JSON needs to, subject and body. |

## blasto:fastmail

Read the café inbox, save a draft and send a reply from Fastmail.

Example: `listMessages("tea")`

Guide: `docs/language/fastmail.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listMessages(query: string): string` | `string` | List messages that match a search. |
| `listThreads(query: string): string` | `string` | List threads that match a search. |
| `getMessage(id: string): string` | `string` | Read one message, including its text. |
| `getAttachment(id: string, attachmentId: string): string` | `string` | Read one attachment as JSON with its bytes. |
| `listDrafts(): string` | `string` | List saved drafts. |
| `createDraft(json: string): string` | `string` | Save a draft from JSON with to, subject and body. |
| `updateDraft(id: string, json: string): string` | `string` | Replace a saved draft. |
| `deleteDraft(id: string): string` | `string` | Delete a saved draft. |
| `send(json: string): string` | `string` | Send a message. JSON can include a reply, a forward or attachments. |
| `sendDraft(id: string): string` | `string` | Send a saved draft. |
| `listLabels(): string` | `string` | List labels or folders. |
| `createLabel(name: string): string` | `string` | Create a label or folder. |
| `deleteLabel(id: string): string` | `string` | Delete a label or folder. |
| `addLabel(id: string, labelId: string): string` | `string` | Add a label or folder to a message. |
| `removeLabel(id: string, labelId: string): string` | `string` | Remove a label or folder from a message. |
| `markRead(id: string): string` | `string` | Mark a message as read. |
| `markUnread(id: string): string` | `string` | Mark a message as unread. |
| `archive(id: string): string` | `string` | Archive a message. |
| `trash(id: string): string` | `string` | Move a message to trash. |
| `deleteMessage(id: string): string` | `string` | Delete a message. |

## blasto:shopify

List products and read an order from a Shopify shop.

Example: `listProducts("tea")`

Guide: `docs/language/shopify.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listProducts(query: string): string` | `string` | List products that match a search. |
| `getProduct(id: string): string` | `string` | Read one product by ID. |
| `createProduct(json: string): string` | `string` | Create a product from JSON. |
| `updateProduct(id: string, json: string): string` | `string` | Update a product from JSON. |
| `deleteProduct(id: string): string` | `string` | Delete a product. |
| `listOrders(query: string): string` | `string` | List orders that match a search. |
| `getOrder(id: string): string` | `string` | Read one order by ID. |

## blasto:woocommerce

List products and read an order from a WooCommerce shop.

Example: `listProducts("tea")`

Guide: `docs/language/woocommerce.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listProducts(query: string): string` | `string` | List products that match a search. |
| `getProduct(id: string): string` | `string` | Read one product by ID. |
| `createProduct(json: string): string` | `string` | Create a product from JSON. |
| `updateProduct(id: string, json: string): string` | `string` | Update a product from JSON. |
| `deleteProduct(id: string): string` | `string` | Delete a product. |
| `listOrders(query: string): string` | `string` | List orders that match a search. |
| `getOrder(id: string): string` | `string` | Read one order by ID. |

## blasto:square

List payments and save a customer in Square.

Example: `listPayments("today")`

Guide: `docs/language/square.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listPayments(query: string): string` | `string` | List payments that match a search. |
| `getPayment(id: string): string` | `string` | Read one payment by ID. |
| `listCustomers(query: string): string` | `string` | List customers that match a search. |
| `createCustomer(json: string): string` | `string` | Create a customer from JSON. |
| `listCatalog(query: string): string` | `string` | List catalog items. |

## blasto:paypal

Create a PayPal order and capture the payment.

Example: `createOrder("{\"amount\":\"3.00\"}")`

Guide: `docs/language/paypal.md`

| Function | Result | What it does |
| --- | --- | --- |
| `createOrder(json: string): string` | `string` | Create an order from JSON. |
| `getOrder(id: string): string` | `string` | Read one order by ID. |
| `captureOrder(id: string): string` | `string` | Capture payment for an order. |
| `listOrders(query: string): string` | `string` | List orders that match a search. |

## blasto:amazon

List Amazon orders and look up a catalog item.

Example: `listOrders("open")`

Guide: `docs/language/amazon.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listOrders(query: string): string` | `string` | List orders that match a search. |
| `getOrder(id: string): string` | `string` | Read one order by ID. |
| `listCatalog(query: string): string` | `string` | List catalog items. |
| `getCatalogItem(id: string): string` | `string` | Read one catalog item by ID. |

## blasto:x

Search posts and publish a short update on X.

Example: `searchPosts("tea")`

Guide: `docs/language/x.md`

| Function | Result | What it does |
| --- | --- | --- |
| `searchPosts(query: string): string` | `string` | Search posts. |
| `getPost(id: string): string` | `string` | Read one post by ID. |
| `createPost(json: string): string` | `string` | Publish a post from JSON. |
| `deletePost(id: string): string` | `string` | Delete a post. |
| `getUser(id: string): string` | `string` | Read the signed-in user or a named user. |

## blasto:meta

List posts and publish an update on a Meta page.

Example: `listPosts("page-1")`

Guide: `docs/language/meta.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listPosts(id: string): string` | `string` | List posts on a page. |
| `getPost(id: string): string` | `string` | Read one post by ID. |
| `createPost(id: string, json: string): string` | `string` | Publish a post from JSON. |
| `deletePost(id: string): string` | `string` | Delete a post. |

## blasto:linkedin

Read a LinkedIn profile and publish a post.

Example: `getProfile()`

Guide: `docs/language/linkedin.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getProfile(): string` | `string` | Read the signed-in profile. |
| `createPost(json: string): string` | `string` | Publish a post from JSON. |
| `getPost(id: string): string` | `string` | Read one post by ID. |
| `deletePost(id: string): string` | `string` | Delete a post. |

## blasto:youtube

Search videos and list playlists on YouTube.

Example: `search("tea")`

Guide: `docs/language/youtube.md`

| Function | Result | What it does |
| --- | --- | --- |
| `search(query: string): string` | `string` | Search videos. |
| `getVideo(id: string): string` | `string` | Read one video by ID. |
| `listPlaylists(query: string): string` | `string` | List playlists. |

## blasto:tiktok

List videos on a TikTok account.

Example: `listVideos("tea")`

Guide: `docs/language/tiktok.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listVideos(query: string): string` | `string` | List videos. |
| `getVideo(id: string): string` | `string` | Read one video by ID. |

## blasto:reddit

List posts and submit a post on Reddit.

Example: `listPosts("tea")`

Guide: `docs/language/reddit.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listPosts(query: string): string` | `string` | List posts that match a search. |
| `getPost(id: string): string` | `string` | Read one post by ID. |
| `submitPost(json: string): string` | `string` | Submit a post from JSON. |
| `comment(json: string): string` | `string` | Add a comment from JSON. |

## blasto:airtable

List and update rows in a café base.

Example: `listRecords("base-1", "Menu")`

Guide: `docs/language/airtable.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listRecords(base: string, table: string): string` | `string` | List records in a table. |
| `getRecord(base: string, table: string, id: string): string` | `string` | Read one record by ID. |
| `createRecord(base: string, table: string, json: string): string` | `string` | Create a record from JSON. |
| `updateRecord(base: string, table: string, id: string, json: string): string` | `string` | Update a record from JSON. |
| `deleteRecord(base: string, table: string, id: string): string` | `string` | Delete a record. |

## blasto:asana

List and update tasks in an Asana project.

Example: `listTasks("today")`

Guide: `docs/language/asana.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listTasks(query: string): string` | `string` | List tasks that match a search. |
| `getTask(id: string): string` | `string` | Read one task by ID. |
| `createTask(json: string): string` | `string` | Create a task from JSON. |
| `updateTask(id: string, json: string): string` | `string` | Update a task from JSON. |
| `deleteTask(id: string): string` | `string` | Delete a task. |

## blasto:jira

Search and update issues in Jira.

Example: `searchIssues("tea")`

Guide: `docs/language/jira.md`

| Function | Result | What it does |
| --- | --- | --- |
| `searchIssues(query: string): string` | `string` | Search issues. |
| `getIssue(id: string): string` | `string` | Read one issue by ID. |
| `createIssue(json: string): string` | `string` | Create an issue from JSON. |
| `updateIssue(id: string, json: string): string` | `string` | Update an issue from JSON. |
| `commentIssue(id: string, json: string): string` | `string` | Add a comment to an issue. |
| `deleteIssue(id: string): string` | `string` | Delete an issue. |

## blasto:clickup

List and update tasks in ClickUp.

Example: `listTasks("list-1")`

Guide: `docs/language/clickup.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listTasks(id: string): string` | `string` | List tasks in a list. |
| `getTask(id: string): string` | `string` | Read one task by ID. |
| `createTask(id: string, json: string): string` | `string` | Create a task from JSON. |
| `updateTask(id: string, json: string): string` | `string` | Update a task from JSON. |
| `deleteTask(id: string): string` | `string` | Delete a task. |

## blasto:trello

List boards and update cards in Trello.

Example: `listBoards()`

Guide: `docs/language/trello.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listBoards(): string` | `string` | List boards. |
| `listCards(id: string): string` | `string` | List cards on a board. |
| `getCard(id: string): string` | `string` | Read one card by ID. |
| `createCard(json: string): string` | `string` | Create a card from JSON. |
| `updateCard(id: string, json: string): string` | `string` | Update a card from JSON. |
| `deleteCard(id: string): string` | `string` | Delete a card. |

## blasto:calendly

List Calendly events and cancel a booking.

Example: `getUser()`

Guide: `docs/language/calendly.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getUser(): string` | `string` | Read the signed-in user. |
| `listEvents(query: string): string` | `string` | List events that match a search. |
| `getEvent(id: string): string` | `string` | Read one event by ID. |
| `listInvitees(id: string): string` | `string` | List invitees for an event. |
| `cancelEvent(id: string, json: string): string` | `string` | Cancel an event. |

## blasto:docusign

List envelopes and send a document for signature.

Example: `listEnvelopes("sent")`

Guide: `docs/language/docusign.md`

| Function | Result | What it does |
| --- | --- | --- |
| `listEnvelopes(query: string): string` | `string` | List envelopes that match a search. |
| `getEnvelope(id: string): string` | `string` | Read one envelope by ID. |
| `createEnvelope(json: string): string` | `string` | Create an envelope from JSON. |
| `updateEnvelope(id: string, json: string): string` | `string` | Update an envelope from JSON. |

## blasto:supabase

Read and change tables through the Supabase REST API.

Example: `select("menu", "select=name")`

Guide: `docs/language/supabase.md`

| Function | Result | What it does |
| --- | --- | --- |
| `select(table: string, query: string): string` | `string` | Read rows from a table with a PostgREST query. |
| `insert(table: string, row: string): string` | `string` | Insert one JSON row into a table. |
| `update(table: string, query: string, row: string): string` | `string` | Change matching rows with a JSON object. |
| `remove(table: string, query: string): string` | `string` | Delete matching rows from a table. |

## blasto:firebase

Read and change documents through the Firebase REST API.

Example: `get("menus/today")`

Guide: `docs/language/firebase.md`

| Function | Result | What it does |
| --- | --- | --- |
| `get(path: string): string` | `string` | Read the JSON saved at a path. |
| `set(path: string, document: string): string` | `string` | Save JSON at a path. Replace any older value. |
| `remove(path: string): string` | `string` | Delete the value at a path. |

## blasto:auth0

Look up and create users through the Auth0 API.

Example: `getUser("auth0|1")`

Guide: `docs/language/auth0.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getUser(id: string): string` | `string` | Read one user by ID. |
| `createUser(body: string): string` | `string` | Create a user from JSON. |
| `listUsers(query: string): string` | `string` | List users with a query string. |

## blasto:clerk

Look up and create users through the Clerk API.

Example: `getUser("user_1")`

Guide: `docs/language/clerk.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getUser(id: string): string` | `string` | Read one user by ID. |
| `listUsers(query: string): string` | `string` | List users with a query string. |
| `createUser(body: string): string` | `string` | Create a user from JSON. |

## blasto:s3

Save, read and delete files in Amazon S3.

Example: `get("cafe", "menu.txt")`

Guide: `docs/language/s3.md`

| Function | Result | What it does |
| --- | --- | --- |
| `get(bucket: string, key: string): string` | `string` | Read a text file from S3. Fail if there is none. |
| `put(bucket: string, key: string, body: string): string` | `string` | Save text in S3. Replace an older file with the same key. |
| `delete(bucket: string, key: string): string` | `string` | Delete an S3 object. Succeed even if it was already gone. |

## blasto:r2

Save, read and delete files in Cloudflare R2.

Example: `get("menu.txt")`

Guide: `docs/language/r2.md`

| Function | Result | What it does |
| --- | --- | --- |
| `get(key: string): string` | `string` | Read a text file from R2. Fail if there is none. |
| `put(key: string, body: string): string` | `string` | Save text in R2. Replace an older file with the same key. |
| `delete(key: string): string` | `string` | Delete an R2 object. |

## blasto:datadog

Send metrics, logs and events to Datadog.

Example: `metric("cafe.cups", "3")`

Guide: `docs/language/datadog.md`

| Function | Result | What it does |
| --- | --- | --- |
| `metric(name: string, value: string): string` | `string` | Send one metric value. |
| `log(message: string): string` | `string` | Send one log message. |
| `event(title: string, text: string): string` | `string` | Send one event with a title and text. |

## blasto:sentry

Send error reports to Sentry.

Example: `capture("menu missing")`

Guide: `docs/language/sentry.md`

| Function | Result | What it does |
| --- | --- | --- |
| `capture(message: string): string` | `string` | Send one error message. |
| `event(body: string): string` | `string` | Send one JSON event. |

## blasto:pagerduty

Open, acknowledge and resolve PagerDuty alerts.

Example: `trigger("oven down")`

Guide: `docs/language/pagerduty.md`

| Function | Result | What it does |
| --- | --- | --- |
| `trigger(summary: string): string` | `string` | Open an alert with a short summary. |
| `resolve(dedupKey: string): string` | `string` | Resolve an alert with its dedup key. |
| `acknowledge(dedupKey: string): string` | `string` | Acknowledge an alert with its dedup key. |

## blasto:appstore

Call the App Store from a Blasto program.

Example: `getTransaction("123")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getTransaction(id: string): string` | `string` | Read transaction on the App Store and return the reply as text. |
| `getTransactionHistory(id: string): string` | `string` | Read transaction history on the App Store and return the reply as text. |
| `getSubscriptionStatuses(id: string): string` | `string` | Read subscription statuses on the App Store and return the reply as text. |
| `lookupOrder(id: string): string` | `string` | Look up order on the App Store and return the reply as text. |

## blasto:apns

Call Apple Push Notification service from a Blasto program.

Example: `send("123", "{}")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `send(id: string, json: string): string` | `string` | Send items on Apple Push Notification service and return the reply as text. |

## blasto:applepay

Call Apple Pay from a Blasto program.

Example: `startSession("{}")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `startSession(json: string): string` | `string` | Start session on Apple Pay and return the reply as text. |

## blasto:cloudkit

Call CloudKit from a Blasto program.

Example: `queryRecords("123", "{}")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `queryRecords(id: string, json: string): string` | `string` | Call queryRecords on CloudKit and return the reply as text. |
| `lookupRecords(id: string, json: string): string` | `string` | Look up records on CloudKit and return the reply as text. |
| `modifyRecords(id: string, json: string): string` | `string` | Change records on CloudKit and return the reply as text. |

## blasto:quickbooks

Call QuickBooks from a Blasto program.

Example: `getCompany("123")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getCompany(id: string): string` | `string` | Read company on QuickBooks and return the reply as text. |
| `getInvoice(companyId: string, id: string): string` | `string` | Read invoice on QuickBooks and return the reply as text. |
| `createInvoice(id: string, json: string): string` | `string` | Create invoice on QuickBooks and return the reply as text. |
| `query(id: string, query: string): string` | `string` | Run a query on QuickBooks and return the reply as text. |

## blasto:xero

Call Xero from a Blasto program.

Example: `getOrganisation()`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getOrganisation(): string` | `string` | Read organisation on Xero and return the reply as text. |
| `getInvoices(): string` | `string` | Read invoices on Xero and return the reply as text. |
| `createInvoice(json: string): string` | `string` | Create invoice on Xero and return the reply as text. |
| `getContacts(): string` | `string` | Read contacts on Xero and return the reply as text. |

## blasto:plaid

Call Plaid from a Blasto program.

Example: `createLinkToken("{}")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `createLinkToken(json: string): string` | `string` | Create link token on Plaid and return the reply as text. |
| `exchangePublicToken(json: string): string` | `string` | Exchange public token on Plaid and return the reply as text. |
| `getAccounts(json: string): string` | `string` | Read accounts on Plaid and return the reply as text. |
| `getTransactions(json: string): string` | `string` | Read transactions on Plaid and return the reply as text. |

## blasto:coinbase

Call Coinbase from a Blasto program.

Example: `getAccounts()`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getAccounts(): string` | `string` | Read accounts on Coinbase and return the reply as text. |
| `getAccount(id: string): string` | `string` | Read account on Coinbase and return the reply as text. |
| `sendMoney(id: string, json: string): string` | `string` | Send money on Coinbase and return the reply as text. |
| `getExchangeRates(): string` | `string` | Read exchange rates on Coinbase and return the reply as text. |

## blasto:zendesk

Call Zendesk from a Blasto program.

Example: `getTicket("123")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getTicket(id: string): string` | `string` | Read ticket on Zendesk and return the reply as text. |
| `createTicket(json: string): string` | `string` | Create ticket on Zendesk and return the reply as text. |
| `listTickets(): string` | `string` | List tickets on Zendesk and return the reply as text. |
| `updateTicket(id: string, json: string): string` | `string` | Change ticket on Zendesk and return the reply as text. |

## blasto:intercom

Call Intercom from a Blasto program.

Example: `getContact("123")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getContact(id: string): string` | `string` | Read contact on Intercom and return the reply as text. |
| `createContact(json: string): string` | `string` | Create contact on Intercom and return the reply as text. |
| `listConversations(): string` | `string` | List conversations on Intercom and return the reply as text. |
| `reply(id: string, json: string): string` | `string` | Reply with items on Intercom and return the reply as text. |

## blasto:freshdesk

Call Freshdesk from a Blasto program.

Example: `getTicket("123")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getTicket(id: string): string` | `string` | Read ticket on Freshdesk and return the reply as text. |
| `createTicket(json: string): string` | `string` | Create ticket on Freshdesk and return the reply as text. |
| `listTickets(): string` | `string` | List tickets on Freshdesk and return the reply as text. |
| `updateTicket(id: string, json: string): string` | `string` | Change ticket on Freshdesk and return the reply as text. |

## blasto:shippo

Call Shippo from a Blasto program.

Example: `createShipment("{}")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `createShipment(json: string): string` | `string` | Create shipment on Shippo and return the reply as text. |
| `getRates(id: string): string` | `string` | Read rates on Shippo and return the reply as text. |
| `createTransaction(json: string): string` | `string` | Create transaction on Shippo and return the reply as text. |
| `getTracking(id: string, id2: string): string` | `string` | Read tracking on Shippo and return the reply as text. |

## blasto:easypost

Call EasyPost from a Blasto program.

Example: `createShipment("{}")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `createShipment(json: string): string` | `string` | Create shipment on EasyPost and return the reply as text. |
| `buyShipment(id: string, json: string): string` | `string` | Buy shipment on EasyPost and return the reply as text. |
| `getTracker(id: string): string` | `string` | Read tracker on EasyPost and return the reply as text. |
| `createTracker(json: string): string` | `string` | Create tracker on EasyPost and return the reply as text. |

## blasto:ups

Call UPS from a Blasto program.

Example: `track("123")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `track(id: string): string` | `string` | Track items on UPS and return the reply as text. |
| `rate(json: string): string` | `string` | Get rates for items on UPS and return the reply as text. |
| `ship(json: string): string` | `string` | Ship items on UPS and return the reply as text. |

## blasto:fedex

Call FedEx from a Blasto program.

Example: `track("{}")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `track(json: string): string` | `string` | Track items on FedEx and return the reply as text. |
| `rate(json: string): string` | `string` | Get rates for items on FedEx and return the reply as text. |
| `ship(json: string): string` | `string` | Ship items on FedEx and return the reply as text. |

## blasto:usps

Call USPS from a Blasto program.

Example: `track("123")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `track(id: string): string` | `string` | Track items on USPS and return the reply as text. |
| `rate(json: string): string` | `string` | Get rates for items on USPS and return the reply as text. |
| `createLabel(json: string): string` | `string` | Create label on USPS and return the reply as text. |

## blasto:mux

Call Mux from a Blasto program.

Example: `createAsset("{}")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `createAsset(json: string): string` | `string` | Create asset on Mux and return the reply as text. |
| `getAsset(id: string): string` | `string` | Read asset on Mux and return the reply as text. |
| `createLiveStream(json: string): string` | `string` | Create live stream on Mux and return the reply as text. |
| `getLiveStream(id: string): string` | `string` | Read live stream on Mux and return the reply as text. |

## blasto:cloudinary

Call Cloudinary from a Blasto program.

Example: `upload("123", "{}")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `upload(id: string, json: string): string` | `string` | Upload items on Cloudinary and return the reply as text. |
| `getResource(id: string, id2: string): string` | `string` | Read resource on Cloudinary and return the reply as text. |
| `deleteResource(id: string, id2: string, json: string): string` | `string` | Delete resource on Cloudinary and return the reply as text. |

## blasto:elevenlabs

Call ElevenLabs from a Blasto program.

Example: `textToSpeech("123", "{}")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `textToSpeech(id: string, json: string): string` | `string` | Turn text into speech with ElevenLabs and return the audio as base64. |
| `listVoices(): string` | `string` | List voices on ElevenLabs and return the reply as text. |
| `getVoice(id: string): string` | `string` | Read voice on ElevenLabs and return the reply as text. |

## blasto:spotify

Call Spotify from a Blasto program.

Example: `getTrack("123")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getTrack(id: string): string` | `string` | Read track on Spotify and return the reply as text. |
| `search(q: string): string` | `string` | Search Spotify and return the reply as text. |
| `getPlaylist(id: string): string` | `string` | Read playlist on Spotify and return the reply as text. |
| `getMe(): string` | `string` | Read the signed-in Spotify account. |

## blasto:figma

Call Figma from a Blasto program.

Example: `getFile("123")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getFile(id: string): string` | `string` | Read file on Figma and return the reply as text. |
| `getFileNodes(id: string, ids: string): string` | `string` | Read file nodes on Figma and return the reply as text. |
| `getComments(id: string): string` | `string` | Read comments on Figma and return the reply as text. |
| `postComment(id: string, json: string): string` | `string` | Post comment on Figma and return the reply as text. |

## blasto:gmaps

Call Google Maps from a Blasto program.

Example: `geocode("1 Main St")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `geocode(address: string): string` | `string` | Look up items on Google Maps and return the reply as text. |
| `reverseGeocode(latlng: string): string` | `string` | Look up the address of a map point with Google Maps and return the reply as text. |
| `directions(origin: string, destination: string): string` | `string` | Call directions on Google Maps and return the reply as text. |
| `distanceMatrix(origins: string, destinations: string): string` | `string` | Call distanceMatrix on Google Maps and return the reply as text. |

## blasto:mapbox

Call Mapbox from a Blasto program.

Example: `geocode("123")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `geocode(id: string): string` | `string` | Look up items on Mapbox and return the reply as text. |
| `reverseGeocode(id: string): string` | `string` | Look up the address of a map point with Mapbox and return the reply as text. |
| `directions(id: string): string` | `string` | Call directions on Mapbox and return the reply as text. |

## blasto:openweather

Call OpenWeather from a Blasto program.

Example: `current("tea")`

Guide: `docs/language/sdks.md`

| Function | Result | What it does |
| --- | --- | --- |
| `current(q: string): string` | `string` | Read the current weather from OpenWeather and return the reply as text. |
| `forecast(q: string): string` | `string` | Read the weather forecast from OpenWeather and return the reply as text. |
| `geocode(q: string): string` | `string` | Look up items on OpenWeather and return the reply as text. |

## blasto:stripe

Create customers, take card payments and refund a charge with Stripe.

Example: `createCustomer("{\"name\":\"Tea\"}")`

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

Example: `postMessage("cafe", "Tea is ready")`

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `postMessage(channel: string, text: string): string` | `string` | Post a message to a Slack channel. |
| `updateMessage(channel: string, ts: string, text: string): string` | `string` | Change a Slack message. |
| `listChannels(): string` | `string` | List Slack channels as JSON. |
| `getUser(id: string): string` | `string` | Read a Slack user by ID. |

## blasto:twilio

Send a text message and read Twilio replies.

Example: `sendSms("+15555550100", "+15555550101", "Tea is ready")`

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `sendSms(to: string, from: string, body: string): string` | `string` | Send a text message with Twilio. |
| `getMessage(sid: string): string` | `string` | Read a Twilio message by SID. |
| `listMessages(): string` | `string` | List recent Twilio messages as JSON. |

## blasto:sendgrid

Send an email with SendGrid.

Example: `sendEmail("{\"personalizations\":[]}")`

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `sendEmail(mailJson: string): string` | `string` | Send an email with SendGrid from a JSON body. |

## blasto:resend

Send an email with Resend and read the saved message.

Example: `sendEmail("{\"from\":\"cafe@example.com\",\"to\":[\"guest@example.com\"],\"subject\":\"Tea\",\"text\":\"Ready\"}")`

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `sendEmail(mailJson: string): string` | `string` | Send an email with Resend from a JSON body. |
| `getEmail(id: string): string` | `string` | Read a Resend email by ID. |

## blasto:discord

Send, edit and delete messages in Discord.

Example: `sendMessage("123", "Tea is ready")`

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

Example: `chat("{\"model\":\"gpt-4.1-mini\",\"messages\":[]}")`

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `chat(bodyJson: string): string` | `string` | Send a chat request to OpenAI as JSON. |
| `embeddings(bodyJson: string): string` | `string` | Ask OpenAI for embeddings from a JSON body. |
| `listModels(): string` | `string` | List OpenAI models as JSON. |

## blasto:anthropic

Ask Anthropic for a message reply.

Example: `messages("{\"model\":\"claude-3-5-haiku-latest\",\"max_tokens\":32,\"messages\":[]}")`

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `messages(bodyJson: string): string` | `string` | Send a message request to Anthropic as JSON. |

## blasto:xai

Ask xAI for a chat reply or the model list.

Example: `chat("{\"model\":\"grok-2\",\"messages\":[]}")`

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `chat(bodyJson: string): string` | `string` | Send a chat request to xAI as JSON. |
| `listModels(): string` | `string` | List xAI models as JSON. |

## blasto:github

Read a GitHub repository, issues, pull requests and users.

Example: `getRepo("cafe", "menu")`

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

Example: `query("{\"query\":\"{ viewer { id } }\"}")`

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `query(bodyJson: string): string` | `string` | Send a GraphQL request to Linear as JSON. |
| `createIssue(issueJson: string): string` | `string` | Create a Linear issue from a JSON body. |
| `getIssue(id: string): string` | `string` | Read a Linear issue by ID. |

## blasto:notion

Read, search and create Notion pages.

Example: `getPage("page-id")`

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getPage(id: string): string` | `string` | Read a Notion page by ID. |
| `queryDatabase(id: string, bodyJson: string): string` | `string` | Query a Notion database with a JSON body. |
| `createPage(bodyJson: string): string` | `string` | Create a Notion page from a JSON body. |
| `search(bodyJson: string): string` | `string` | Search Notion with a JSON body. |

## blasto:hubspot

Read, create and update HubSpot contacts.

Example: `getContact("123")`

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `getContact(id: string): string` | `string` | Read a HubSpot contact by ID. |
| `createContact(bodyJson: string): string` | `string` | Create a HubSpot contact from a JSON body. |
| `updateContact(id: string, bodyJson: string): string` | `string` | Update a HubSpot contact from a JSON body. |
| `listContacts(): string` | `string` | List HubSpot contacts as JSON. |

## blasto:salesforce

Query Salesforce and read, create or update a record.

Example: `query("SELECT Id FROM Account")`

Guide: `docs/language/services.md`

| Function | Result | What it does |
| --- | --- | --- |
| `query(soql: string): string` | `string` | Run a Salesforce SOQL query. |
| `getRecord(sobject: string, id: string): string` | `string` | Read a Salesforce record by type and ID. |
| `createRecord(sobject: string, bodyJson: string): string` | `string` | Create a Salesforce record from a JSON body. |
| `updateRecord(sobject: string, id: string, bodyJson: string): string` | `string` | Update a Salesforce record from a JSON body. |

## blasto:cgi

Read a URL-encoded POST form in a native CGI program.

Example: `formField("name")`

Guide: `docs/language/web.md`

| Function | Result | What it does |
| --- | --- | --- |
| `formField(name: string): string` | `string` | Read one field from a POST body of up to 8192 bytes. Reject missing or duplicate fields. |

## blasto:fs

Read and save files on the computer that runs the program.

Example: `readBytes("photo.png")`

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `readBytes(path: string): bytes` | `bytes` | Read up to 1 MiB, including binary data. |
| `readText(path: string): string` | `string` | Read a UTF-8 file. Fail if it is missing, too large or not text. |
| `writeText(path: string, content: string): string` | `string` | Replace a file or create a new one. Return OK. |
| `appendText(path: string, content: string): string` | `string` | Add text to the end of a file or create a new one. Return OK. |
| `exists(path: string): boolean` | `boolean` | Return true if a file or folder has this path. |
| `removeFile(path: string): string` | `string` | Delete a file. Folders stay. Return OK. |
| `createDir(path: string): string` | `string` | Create a folder and any missing parents. An existing folder is fine. |
| `listDir(path: string): string` | `string` | Return a JSON array of names in a folder, in order. |

## blasto:path

Join, split and tidy file paths as text.

Example: `join("cafe", "menu.txt")`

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

Example: `get("CAFE_NAME")`

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `get(name: string): string` | `string` | Read an environment variable. Fail if it is not set. |
| `has(name: string): boolean` | `boolean` | Return true if the variable is set. |
| `currentDir(): string` | `string` | Return the folder where the program runs. Native programs and servers only. |

## blasto:time

Read the clock, write dates and pause for a short time.

Example: `nowIso()`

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

Example: `get("{\"name\":\"Tea\"}", "/name")`

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `get(jsonText: string, pointer: string): string` | `string` | Read one value from JSON with a pointer such as /items/0/name. |
| `pretty(jsonText: string): string` | `string` | Write JSON on many lines so it is easy to read. |
| `minify(jsonText: string): string` | `string` | Write JSON without extra spaces. |
| `validate(jsonText: string): boolean` | `boolean` | Return true if the text is valid JSON. |

## blasto:regex

Find and replace text with a pattern.

Example: `isMatch("[0-9]+", "Table 12")`

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `isMatch(pattern: string, text: string): boolean` | `boolean` | Return true if any part of the text matches the pattern. |
| `find(pattern: string, text: string): string` | `string` | Return the first match. Fail if there is none. |
| `replaceAll(pattern: string, text: string, replacement: string): string` | `string` | Replace every match. $1 to $9 stand for groups. |

## blasto:url

Take a web address apart or build one.

Example: `parse("https://example.com/menu?day=fri")`

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `parse(urlText: string): string` | `string` | Split a web address into a JSON object of parts. |
| `encode(text: string): string` | `string` | Encode text for use in a URL. |
| `decode(text: string): string` | `string` | Decode URL text. |
| `join(base: string, relative: string): string` | `string` | Resolve a relative address against a base URL. |

## blasto:compress

Make long text smaller with gzip.

Example: `gzip("Mint tea")`

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `gzip(text: string): string` | `string` | Pack text with gzip and return base64. |
| `gunzip(base64Data: string): string` | `string` | Unpack gzip data from base64. |

## blasto:process

Read arguments, run another program and set the exit code.

Example: `args()`

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `args(): string` | `string` | Return the program arguments as a JSON array. The program name is omitted. |
| `run(program: string, argsJson: string): string` | `string` | Run another program and return JSON with code, stdout and stderr. |
| `exit(code: string): void` | `void` | End a command-line program with a u32 code from 0 to 255. |

## blasto:sync

Keep values that every part of a running program can share.

Example: `set("drink", "Mint tea")`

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

Example: `sha256Bytes(Bytes.fromString("Tea"))`

Guide: `docs/language/crypto.md`

| Function | Result | What it does |
| --- | --- | --- |
| `sha256Bytes(data: bytes): string` | `string` | Return the SHA-256 fingerprint of raw bytes as lowercase hex. |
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

Example: `parse("name,price
Tea,3")`

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `parse(csvText: string): string` | `string` | Read CSV text and return a JSON list of rows, where every cell is text. |
| `parseRecords(csvText: string): string` | `string` | Read CSV text whose first row names the columns and return a JSON list of objects. |
| `stringify(jsonText: string): string` | `string` | Turn a JSON list of rows into CSV text. |
| `stringifyRecords(jsonText: string): string` | `string` | Turn a JSON list of objects into CSV text, with their names in the first row. |

## blasto:yaml

Read and write YAML settings as JSON text.

Example: `parse("name: Tea")`

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `parse(yamlText: string): string` | `string` | Read YAML text and return it as JSON text. |
| `stringify(jsonText: string): string` | `string` | Turn JSON text into YAML text. |

## blasto:toml

Read and write TOML settings as JSON text.

Example: `parse("name = \"Tea\"")`

Guide: `docs/language/core-modules.md`

| Function | Result | What it does |
| --- | --- | --- |
| `parse(tomlText: string): string` | `string` | Read TOML text and return it as JSON text. |
| `stringify(jsonText: string): string` | `string` | Turn JSON text into TOML text. |

