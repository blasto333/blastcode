# blasto:stripe

Create customers, take card payments and refund a charge with Stripe.

Example: `createCustomer("{\"name\":\"Tea\"}")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## createCustomer

`createCustomer(fieldsJson: string): string`

Create a Stripe customer from a JSON object of fields.

Example: `createCustomer("{\"name\":\"Tea\"}")`

## getCustomer

`getCustomer(id: string): string`

Read a Stripe customer by ID.

Example: `getCustomer("cus_tea")`

## createPaymentIntent

`createPaymentIntent(fieldsJson: string): string`

Create a Stripe payment from a JSON object of fields.

Example: `createPaymentIntent("{\"amount\":500,\"currency\":\"usd\"}")`

## getPaymentIntent

`getPaymentIntent(id: string): string`

Read a Stripe payment by ID.

Example: `getPaymentIntent("pi_tea")`

## createRefund

`createRefund(fieldsJson: string): string`

Refund a Stripe payment from a JSON object of fields.

Example: `createRefund("{\"payment_intent\":\"pi_tea\"}")`
