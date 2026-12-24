# blasto:slack

Post, update and read messages in Slack.

Example: `postMessage("cafe", "Tea is ready")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## postMessage

`postMessage(channel: string, text: string): string`

Post a message to a Slack channel.

Example: `postMessage("cafe", "Tea is ready")`

## updateMessage

`updateMessage(channel: string, ts: string, text: string): string`

Change a Slack message.

Example: `updateMessage("cafe", "123.456", "Tea is ready")`

## listChannels

`listChannels(): string`

List Slack channels as JSON.

Example: `listChannels()`

## getUser

`getUser(id: string): string`

Read a Slack user by ID.

Example: `getUser("U123")`
