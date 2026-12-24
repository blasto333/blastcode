# blasto:x

Search posts and publish a short update on X.

Example: `searchPosts("tea")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## searchPosts

`searchPosts(query: string): string`

Search posts.

Example: `searchPosts("tea")`

## getPost

`getPost(id: string): string`

Read one post by ID.

Example: `getPost("post-1")`

## createPost

`createPost(json: string): string`

Publish a post from JSON.

Example: `createPost("{\"text\":\"Tea today\"}")`

## deletePost

`deletePost(id: string): string`

Delete a post.

Example: `deletePost("post-1")`

## getUser

`getUser(id: string): string`

Read the signed-in user or a named user.

Example: `getUser("me")`
