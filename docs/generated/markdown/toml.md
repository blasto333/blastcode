# blasto:toml

Read and write TOML settings as JSON text.

Example: `parse("name = \"Tea\"")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## parse

`parse(tomlText: string): string`

Read TOML text and return it as JSON text.

Example: `parse("name = \"Tea\"")`

## stringify

`stringify(jsonText: string): string`

Turn JSON text into TOML text.

Example: `stringify("{\"name\":\"Tea\"}")`
