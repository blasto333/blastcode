# blasto:reddit

List posts and submit a post on Reddit.

Example: `listPosts("tea")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## listPosts

`listPosts(query: string): string`

List posts that match a search.

Example: `listPosts("tea")`

## getPost

`getPost(id: string): string`

Read one post by ID.

Example: `getPost("post-1")`

## submitPost

`submitPost(json: string): string`

Submit a post from JSON.

Example: `submitPost("{\"title\":\"Tea\"}")`

## comment

`comment(json: string): string`

Add a comment from JSON.

Example: `comment("{\"text\":\"Thanks\"}")`
