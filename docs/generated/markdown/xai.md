# blasto:xai

Ask xAI for a chat reply or the model list.

Example: `chat("{\"model\":\"grok-2\",\"messages\":[]}")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## chat

`chat(bodyJson: string): string`

Send a chat request to xAI as JSON.

Example: `chat("{\"model\":\"grok-2\",\"messages\":[]}")`

## listModels

`listModels(): string`

List xAI models as JSON.

Example: `listModels()`
