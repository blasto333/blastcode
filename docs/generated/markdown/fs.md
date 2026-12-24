# blasto:fs

Read and save files on the computer that runs the program.

Example: `readBytes("photo.png")`

Native: yes. Workers: no. WASI: no. Browser: no.

## readBytes

`readBytes(path: string): bytes`

Read up to 1 MiB, including binary data.

Example: `readBytes("photo.png")`

## readText

`readText(path: string): string`

Read a UTF-8 file. Fail if it is missing, too large or not text.

Example: `readText("menu.txt")`

## writeText

`writeText(path: string, content: string): string`

Replace a file or create a new one. Return OK.

Example: `writeText("menu.txt", "Tea")`

## appendText

`appendText(path: string, content: string): string`

Add text to the end of a file or create a new one. Return OK.

Example: `appendText("orders.txt", "Tea\n")`

## exists

`exists(path: string): boolean`

Return true if a file or folder has this path.

Example: `exists("menu.txt")`

## removeFile

`removeFile(path: string): string`

Delete a file. Folders stay. Return OK.

Example: `removeFile("menu.txt")`

## createDir

`createDir(path: string): string`

Create a folder and any missing parents. An existing folder is fine.

Example: `createDir("orders")`

## listDir

`listDir(path: string): string`

Return a JSON array of names in a folder, in order.

Example: `listDir("orders")`
