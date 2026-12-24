# blasto:json

Find a value in JSON text and tidy the text.

Example: `get("{\"name\":\"Tea\"}", "/name")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## get

`get(jsonText: string, pointer: string): string`

Read one value from JSON with a pointer such as /items/0/name.

Example: `get("{\"name\":\"Tea\"}", "/name")`

## pretty

`pretty(jsonText: string): string`

Write JSON on many lines so it is easy to read.

Example: `pretty("{\"name\":\"Tea\"}")`

## minify

`minify(jsonText: string): string`

Write JSON without extra spaces.

Example: `minify("{ \"name\": \"Tea\" }")`

## validate

`validate(jsonText: string): boolean`

Return true if the text is valid JSON.

Example: `validate("{\"name\":\"Tea\"}")`
