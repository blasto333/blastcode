# blasto:mux

Call Mux from a Blasto program.

Example: `createAsset("{}")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## createAsset

`createAsset(json: string): string`

Create asset on Mux and return the reply as text.

Example: `createAsset("{}")`

## getAsset

`getAsset(id: string): string`

Read asset on Mux and return the reply as text.

Example: `getAsset("123")`

## createLiveStream

`createLiveStream(json: string): string`

Create live stream on Mux and return the reply as text.

Example: `createLiveStream("{}")`

## getLiveStream

`getLiveStream(id: string): string`

Read live stream on Mux and return the reply as text.

Example: `getLiveStream("123")`
