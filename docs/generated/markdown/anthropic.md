# blasto:anthropic

Ask Anthropic for a message reply.

Example: `messages("{\"model\":\"claude-3-5-haiku-latest\",\"max_tokens\":32,\"messages\":[]}")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## messages

`messages(bodyJson: string): string`

Send a message request to Anthropic as JSON.

Example: `messages("{\"model\":\"claude-3-5-haiku-latest\",\"max_tokens\":32,\"messages\":[]}")`
