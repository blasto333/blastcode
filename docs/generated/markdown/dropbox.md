# blasto:dropbox

Save, read and list text files in Dropbox.

Example: `download("/menu.txt")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## download

`download(path: string): string`

Read a text file from Dropbox. Fail if there is none.

Example: `download("/menu.txt")`

## upload

`upload(path: string, body: string): string`

Save a text file. Replace an older file and create missing folders.

Example: `upload("/menu.txt", "Tea")`

## deleteFile

`deleteFile(path: string): string`

Delete a file. If the path is a folder, delete everything in it.

Example: `deleteFile("/menu.txt")`

## listFolder

`listFolder(path: string): string`

List a folder as JSON with the name, path and type of each entry.

Example: `listFolder("/")`
