# blasto:sync

Keep values that every part of a running program can share.

Example: `set("drink", "Mint tea")`

Native: yes. Workers: no. WASI: no. Browser: no.

## set

`set(name: string, value: string): string`

Save a shared value. Replace an older value. Return OK.

Example: `set("drink", "Mint tea")`

## get

`get(name: string): string`

Read a shared value. Fail if there is none.

Example: `get("drink")`

## has

`has(name: string): boolean`

Return true if a shared value has this name.

Example: `has("drink")`

## remove

`remove(name: string): string`

Remove a shared value. Succeed even if it was already gone.

Example: `remove("drink")`

## add

`add(name: string, amount: string): string`

Add an i64 amount to a stored number and return the new total.

Example: `add("visits", "1")`

## swap

`swap(name: string, value: string): string`

Replace a shared value and return the previous text, or empty text.

Example: `swap("drink", "Chai")`
