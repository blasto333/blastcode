# blasto:appstore

Call the App Store from a Blasto program.

Example: `getTransaction("123")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getTransaction

`getTransaction(id: string): string`

Read transaction on the App Store and return the reply as text.

Example: `getTransaction("123")`

## getTransactionHistory

`getTransactionHistory(id: string): string`

Read transaction history on the App Store and return the reply as text.

Example: `getTransactionHistory("123")`

## getSubscriptionStatuses

`getSubscriptionStatuses(id: string): string`

Read subscription statuses on the App Store and return the reply as text.

Example: `getSubscriptionStatuses("123")`

## lookupOrder

`lookupOrder(id: string): string`

Look up order on the App Store and return the reply as text.

Example: `lookupOrder("123")`
