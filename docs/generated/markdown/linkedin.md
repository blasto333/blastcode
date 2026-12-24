# blasto:linkedin

Read a LinkedIn profile and publish a post.

Example: `getProfile()`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getProfile

`getProfile(): string`

Read the signed-in profile.

Example: `getProfile()`

## createPost

`createPost(json: string): string`

Publish a post from JSON.

Example: `createPost("{\"text\":\"Tea today\"}")`

## getPost

`getPost(id: string): string`

Read one post by ID.

Example: `getPost("post-1")`

## deletePost

`deletePost(id: string): string`

Delete a post.

Example: `deletePost("post-1")`
