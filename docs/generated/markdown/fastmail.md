# blasto:fastmail

Read the café inbox, save a draft and send a reply from Fastmail.

Example: `listMessages("tea")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## listMessages

`listMessages(query: string): string`

List messages that match a search.

Example: `listMessages("tea")`

## listThreads

`listThreads(query: string): string`

List threads that match a search.

Example: `listThreads("tea")`

## getMessage

`getMessage(id: string): string`

Read one message, including its text.

Example: `getMessage("msg-1")`

## getAttachment

`getAttachment(id: string, attachmentId: string): string`

Read one attachment as JSON with its bytes.

Example: `getAttachment("msg-1", "att-1")`

## listDrafts

`listDrafts(): string`

List saved drafts.

Example: `listDrafts()`

## createDraft

`createDraft(json: string): string`

Save a draft from JSON with to, subject and body.

Example: `createDraft("{\"to\":\"a@b.c\",\"subject\":\"Hi\",\"body\":\"Tea\"}")`

## updateDraft

`updateDraft(id: string, json: string): string`

Replace a saved draft.

Example: `updateDraft("draft-1", "{\"to\":\"a@b.c\",\"subject\":\"Hi\",\"body\":\"Tea\"}")`

## deleteDraft

`deleteDraft(id: string): string`

Delete a saved draft.

Example: `deleteDraft("draft-1")`

## send

`send(json: string): string`

Send a message. JSON can include a reply, a forward or attachments.

Example: `send("{\"to\":\"a@b.c\",\"subject\":\"Hi\",\"body\":\"Tea\"}")`

## sendDraft

`sendDraft(id: string): string`

Send a saved draft.

Example: `sendDraft("draft-1")`

## listLabels

`listLabels(): string`

List labels or folders.

Example: `listLabels()`

## createLabel

`createLabel(name: string): string`

Create a label or folder.

Example: `createLabel("Orders")`

## deleteLabel

`deleteLabel(id: string): string`

Delete a label or folder.

Example: `deleteLabel("label-1")`

## addLabel

`addLabel(id: string, labelId: string): string`

Add a label or folder to a message.

Example: `addLabel("msg-1", "label-1")`

## removeLabel

`removeLabel(id: string, labelId: string): string`

Remove a label or folder from a message.

Example: `removeLabel("msg-1", "label-1")`

## markRead

`markRead(id: string): string`

Mark a message as read.

Example: `markRead("msg-1")`

## markUnread

`markUnread(id: string): string`

Mark a message as unread.

Example: `markUnread("msg-1")`

## archive

`archive(id: string): string`

Archive a message.

Example: `archive("msg-1")`

## trash

`trash(id: string): string`

Move a message to trash.

Example: `trash("msg-1")`

## deleteMessage

`deleteMessage(id: string): string`

Delete a message.

Example: `deleteMessage("msg-1")`
