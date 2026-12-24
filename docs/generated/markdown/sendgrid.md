# blasto:sendgrid

Send an email with SendGrid.

Native: yes. Workers: yes. WASI: no. Browser: no.

## sendEmail

`sendEmail(mailJson: string): string`

Send an email with SendGrid from a JSON body.

Example: `sendEmail("{\"personalizations\":[]}")`
