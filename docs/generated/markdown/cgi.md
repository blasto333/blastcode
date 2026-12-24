# blasto:cgi

Read a URL-encoded POST form in a native CGI program.

Example: `formField("name")`

Native: yes. Workers: no. WASI: no. Browser: no.

## formField

`formField(name: string): string`

Read one field from a POST body of up to 8192 bytes. Reject missing or duplicate fields.

Example: `formField("name")`
