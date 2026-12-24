# blasto:spotify

Call Spotify from a Blasto program.

Example: `getTrack("123")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getTrack

`getTrack(id: string): string`

Read track on Spotify and return the reply as text.

Example: `getTrack("123")`

## search

`search(q: string): string`

Search Spotify and return the reply as text.

Example: `search("tea")`

## getPlaylist

`getPlaylist(id: string): string`

Read playlist on Spotify and return the reply as text.

Example: `getPlaylist("123")`

## getMe

`getMe(): string`

Read the signed-in Spotify account.

Example: `getMe()`
