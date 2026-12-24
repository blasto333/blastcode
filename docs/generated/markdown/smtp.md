# blasto:smtp

Send a message, a reply or a forward through an SMTP server.

Example: `send("{\"to\":\"a@b.c\",\"subject\":\"Hi\",\"body\":\"Tea\"}")`

Native: yes. Workers: no. WASI: no. Browser: no.

## send

`send(json: string): string`

Send a message. JSON needs to, subject and body.

Example: `send("{\"to\":\"a@b.c\",\"subject\":\"Hi\",\"body\":\"Tea\"}")`

## reply

`reply(json: string): string`

Send a reply. JSON also needs inReplyTo.

Example: `reply("{\"to\":\"a@b.c\",\"subject\":\"Hi\",\"body\":\"Tea\",\"inReplyTo\":\"msg-1\"}")`

## forward

`forward(json: string): string`

Forward a message. JSON needs to, subject and body.

Example: `forward("{\"to\":\"a@b.c\",\"subject\":\"Hi\",\"body\":\"Tea\"}")`
