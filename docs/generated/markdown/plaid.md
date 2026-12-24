# blasto:plaid

Call Plaid from a Blasto program.

Example: `createLinkToken("{}")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## createLinkToken

`createLinkToken(json: string): string`

Create link token on Plaid and return the reply as text.

Example: `createLinkToken("{}")`

## exchangePublicToken

`exchangePublicToken(json: string): string`

Exchange public token on Plaid and return the reply as text.

Example: `exchangePublicToken("{}")`

## getAccounts

`getAccounts(json: string): string`

Read accounts on Plaid and return the reply as text.

Example: `getAccounts("{}")`

## getTransactions

`getTransactions(json: string): string`

Read transactions on Plaid and return the reply as text.

Example: `getTransactions("{}")`
