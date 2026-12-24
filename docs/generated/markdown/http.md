# blasto:http

Send requests to web services and return the reply as text.

Native: yes. Workers: yes. WASI: no. Browser: no.

## get

`get(url: string): string`

Fetch a URL with GET and return the reply as text.

Example: `get("https://example.com/menu.txt")`

## post

`post(url: string, body: string): string`

Send a POST body and return the reply as text.

Example: `post("https://example.com/orders", "Tea")`

## put

`put(url: string, body: string): string`

Send a PUT body and return the reply as text.

Example: `put("https://example.com/menu", "Tea")`

## patch

`patch(url: string, body: string): string`

Send a PATCH body and return the reply as text.

Example: `patch("https://example.com/menu", "Tea")`

## del

`del(url: string): string`

Send DELETE. JavaScript reserves the word delete.

Example: `del("https://example.com/orders/1")`

## request

`request(method: GET | POST | PUT | PATCH | DELETE | HEAD | OPTIONS, url: string, body: string): string`

Send a named method. Choose GET, POST, PUT, PATCH, DELETE, HEAD or OPTIONS.

Example: `request("HEAD", "https://example.com/menu", "")`
