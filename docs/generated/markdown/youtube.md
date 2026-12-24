# blasto:youtube

Search videos and list playlists on YouTube.

Example: `search("tea")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## search

`search(query: string): string`

Search videos.

Example: `search("tea")`

## getVideo

`getVideo(id: string): string`

Read one video by ID.

Example: `getVideo("video-1")`

## listPlaylists

`listPlaylists(query: string): string`

List playlists.

Example: `listPlaylists("tea")`
