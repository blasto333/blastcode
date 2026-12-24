# blasto:onedrive

Save a menu file in OneDrive and read it back.

Example: `listFiles("/")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## listFiles

`listFiles(query: string): string`

List files in a folder.

Example: `listFiles("/")`

## download

`download(id: string): string`

Read a file as text or JSON.

Example: `download("menu.txt")`

## upload

`upload(name: string, body: string): string`

Save a file. Replace an older file with the same name.

Example: `upload("menu.txt", "Tea")`

## deleteFile

`deleteFile(id: string): string`

Delete a file.

Example: `deleteFile("menu.txt")`
