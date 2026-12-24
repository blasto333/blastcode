# blasto:twilio

Send a text message and read Twilio replies.

Example: `sendSms("+15555550100", "+15555550101", "Tea is ready")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## sendSms

`sendSms(to: string, from: string, body: string): string`

Send a text message with Twilio.

Example: `sendSms("+15555550100", "+15555550101", "Tea is ready")`

## getMessage

`getMessage(sid: string): string`

Read a Twilio message by SID.

Example: `getMessage("SM123")`

## listMessages

`listMessages(): string`

List recent Twilio messages as JSON.

Example: `listMessages()`
