# blasto:memcached

Keep text for a short time so a program can reuse it.

Example: `get("drink")`

Native: yes. Workers: no. WASI: no. Browser: no.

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

## incr

`incr(key: string): string`

Add one to a stored number and return the new value.

Example: `incr("visits")`
