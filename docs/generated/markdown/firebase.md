# blasto:firebase

Read and change documents through the Firebase REST API.

Example: `get("menus/today")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## get

`get(path: string): string`

Read the JSON saved at a path.

Example: `get("menus/today")`

## set

`set(path: string, document: string): string`

Save JSON at a path. Replace any older value.

Example: `set("menus/today", "{\"item\":\"Tea\"}")`

## remove

`remove(path: string): string`

Delete the value at a path.

Example: `remove("menus/today")`
