# blasto:gdrive

Save, read and find text files in Google Drive.

Example: `download("file-id")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## download

`download(fileId: string): string`

Read a text file from Google Drive by ID.

Example: `download("file-id")`

## upload

`upload(name: string, body: string): string`

Create a text file in the top folder and return its ID.

Example: `upload("menu.txt", "Tea")`

## deleteFile

`deleteFile(fileId: string): string`

Delete a file permanently. A folder ID deletes the files in it too.

Example: `deleteFile("file-id")`

## listFiles

`listFiles(query: string): string`

Find files and return JSON with the id, name and mimeType of each.

Example: `listFiles("name = 'menu.txt'")`
