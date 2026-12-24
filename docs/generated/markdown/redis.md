# blasto:redis

Save small pieces of text under a name, or use Workers KV.

Example: `get("drink")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## get

`get(key: string): string`

Read the text saved under a key. Fail if there is none.

Example: `get("drink")`

## set

`set(key: string, value: string): string`

Save text under a key. Replace any older value.

Example: `set("drink", "Mint tea")`

## del

`del(key: string): string`

Remove a key and return how many keys were removed.

Example: `del("drink")`

## exists

`exists(key: string): string`

Return 1 if the key has a value and 0 if not.

Example: `exists("drink")`

## incr

`incr(key: string): string`

Add one to a stored number and return the new value. Native programs and servers only.

Example: `incr("visits")`
