# blasto:yaml

Read and write YAML settings as JSON text.

Example: `parse("name: Tea")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## parse

`parse(yamlText: string): string`

Read YAML text and return it as JSON text.

Example: `parse("name: Tea")`

## stringify

`stringify(jsonText: string): string`

Turn JSON text into YAML text.

Example: `stringify("{\"name\":\"Tea\"}")`
