# blasto:env

Read settings from the environment or a Worker's variables.

Example: `get("CAFE_NAME")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## get

`get(name: string): string`

Read an environment variable. Fail if it is not set.

Example: `get("CAFE_NAME")`

## has

`has(name: string): boolean`

Return true if the variable is set.

Example: `has("CAFE_NAME")`

## currentDir

`currentDir(): string`

Return the folder where the program runs. Native programs and servers only.

Example: `currentDir()`
