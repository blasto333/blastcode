# blasto:resend

Send an email with Resend and read the saved message.

Example: `sendEmail("{\"from\":\"cafe@example.com\",\"to\":[\"guest@example.com\"],\"subject\":\"Tea\",\"text\":\"Ready\"}")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## sendEmail

`sendEmail(mailJson: string): string`

Send an email with Resend from a JSON body.

Example: `sendEmail("{\"from\":\"cafe@example.com\",\"to\":[\"guest@example.com\"],\"subject\":\"Tea\",\"text\":\"Ready\"}")`

## getEmail

`getEmail(id: string): string`

Read a Resend email by ID.

Example: `getEmail("email_tea")`
