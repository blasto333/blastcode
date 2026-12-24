# blasto:meta

List posts and publish an update on a Meta page.

Example: `listPosts("page-1")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## listPosts

`listPosts(id: string): string`

List posts on a page.

Example: `listPosts("page-1")`

## getPost

`getPost(id: string): string`

Read one post by ID.

Example: `getPost("post-1")`

## createPost

`createPost(id: string, json: string): string`

Publish a post from JSON.

Example: `createPost("page-1", "{\"text\":\"Tea today\"}")`

## deletePost

`deletePost(id: string): string`

Delete a post.

Example: `deletePost("post-1")`
