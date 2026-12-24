# blasto:openai

Ask OpenAI for a chat reply, embeddings or the model list.

Example: `chat("{\"model\":\"gpt-4.1-mini\",\"messages\":[]}")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## chat

`chat(bodyJson: string): string`

Send a chat request to OpenAI as JSON.

Example: `chat("{\"model\":\"gpt-4.1-mini\",\"messages\":[]}")`

## embeddings

`embeddings(bodyJson: string): string`

Ask OpenAI for embeddings from a JSON body.

Example: `embeddings("{\"model\":\"text-embedding-3-small\",\"input\":\"Tea\"}")`

## listModels

`listModels(): string`

List OpenAI models as JSON.

Example: `listModels()`
