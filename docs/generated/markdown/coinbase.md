# blasto:coinbase

Call Coinbase from a Blasto program.

Example: `getAccounts()`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getAccounts

`getAccounts(): string`

Read accounts on Coinbase and return the reply as text.

Example: `getAccounts()`

## getAccount

`getAccount(id: string): string`

Read account on Coinbase and return the reply as text.

Example: `getAccount("123")`

## sendMoney

`sendMoney(id: string, json: string): string`

Send money on Coinbase and return the reply as text.

Example: `sendMoney("123", "{}")`

## getExchangeRates

`getExchangeRates(): string`

Read exchange rates on Coinbase and return the reply as text.

Example: `getExchangeRates()`
