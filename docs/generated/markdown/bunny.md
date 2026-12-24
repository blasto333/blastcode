# blasto:bunny

Save text files in Bunny Storage and clear the delivery cache.

Example: `getFile("menu.txt")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getFile

`getFile(path: string): string`

Read a text file from Bunny Storage. Fail if there is none.

Example: `getFile("menu.txt")`

## putFile

`putFile(path: string, body: string): string`

Save a text file. Replace an older file and create missing folders.

Example: `putFile("menu.txt", "Tea")`

## deleteFile

`deleteFile(path: string): string`

Delete a file. If the path is a folder, delete everything in it.

Example: `deleteFile("menu.txt")`

## listFiles

`listFiles(folderPath: string): string`

List a folder as JSON with the name and type of each entry.

Example: `listFiles("/")`

## purgeCache

`purgeCache(url: string): string`

Drop saved copies of one web address from the CDN.

Example: `purgeCache("https://example.com/menu.txt")`
