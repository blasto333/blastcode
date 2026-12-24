# blasto:compress

Make long text smaller with gzip.

Example: `gzip("Mint tea")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## gzip

`gzip(text: string): string`

Pack text with gzip and return base64.

Example: `gzip("Mint tea")`

## gunzip

`gunzip(base64Data: string): string`

Unpack gzip data from base64.

Example: `gunzip(gzip("Mint tea"))`
