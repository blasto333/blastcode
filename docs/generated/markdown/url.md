# blasto:url

Take a web address apart or build one.

Example: `parse("https://example.com/menu?day=fri")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## parse

`parse(urlText: string): string`

Split a web address into a JSON object of parts.

Example: `parse("https://example.com/menu?day=fri")`

## encode

`encode(text: string): string`

Encode text for use in a URL.

Example: `encode("tea & cake")`

## decode

`decode(text: string): string`

Decode URL text.

Example: `decode("tea%20%26%20cake")`

## join

`join(base: string, relative: string): string`

Resolve a relative address against a base URL.

Example: `join("https://example.com/menu/", "tea")`
