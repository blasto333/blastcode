# Payments, messages and other services

**Source preview.** Your café takes a card payment, sends a text when the order is ready, and posts the day's menu to Slack. These modules call those services for you. The same program can run as a native app or as a Cloudflare Worker.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Look up a customer

You need a Stripe secret key. Save this program as `customer.blasto`.

```text
import { getCustomer } from "blasto:stripe";

function main(): void {
    console.log(getCustomer("cus_tea"));
}
```

Build it, give it the key, then run it.

```sh
target/release/blasto build customer.blasto -o customer
export STRIPE_SECRET_KEY='your-stripe-secret'
./customer
```

It prints the customer as JSON text. No AI is involved.

## Keep keys out of the code

Blasto never accepts a service key in a `.blasto` file. Every option holds the name of an environment variable, never its value.

```text
getCustomer("cus_tea", { tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE" })
```

`baseUrlEnv` names a variable with another web address. Use it for a local test server. The address must start with `https://`, or with `http://` on this computer.

The compiler rejects anything that does not look like a variable name and does not repeat it in the error. This check cannot spot every secret, so review your code before you share it.

`blasto run` and `blasto serve` remove some well-known keys, such as `OPENAI_API_KEY` and `GITHUB_TOKEN`, before they start your program. Pick your own name, such as `CAFE_TOKEN`, or build the program and start it yourself.

## Plan for a failure

A call by itself stops the program when it fails. Add a backup after `??` or read the reason in an `else` block.

```text
if (const customer = getCustomer("cus_tea")) {
    console.log(customer);
} else (const reason) {
    console.log(reason);
}
```

If the key is refused, the reason is `stripe refused the key`.

`blasto test` never opens a connection. Every call fails with `the network is off in tests`, so you can test your backup.

By default a call tries again up to twice when the service is busy. Set `maxRetries` from 0 to 10.

## Choose a module

Each module returns the service reply as text. Bodies you send are JSON text, except Stripe and Twilio, which take the fields those services expect.

| Module | What it can do | Default key |
| --- | --- | --- |
| `blasto:stripe` | `createCustomer`, `getCustomer`, `createPaymentIntent`, `getPaymentIntent`, `createRefund` | `STRIPE_SECRET_KEY` |
| `blasto:slack` | `postMessage`, `updateMessage`, `listChannels`, `getUser` | `SLACK_BOT_TOKEN` |
| `blasto:twilio` | `sendSms`, `getMessage`, `listMessages` | `TWILIO_AUTH_TOKEN` and `TWILIO_ACCOUNT_SID` |
| `blasto:sendgrid` | `sendEmail` | `SENDGRID_API_KEY` |
| `blasto:resend` | `sendEmail`, `getEmail` | `RESEND_API_KEY` |
| `blasto:discord` | `sendMessage`, `getChannel`, `editMessage`, `deleteMessage`, `getMe` | `DISCORD_BOT_TOKEN` |
| `blasto:openai` | `chat`, `embeddings`, `listModels` | `OPENAI_API_KEY` |
| `blasto:anthropic` | `messages` | `ANTHROPIC_API_KEY` |
| `blasto:xai` | `chat`, `listModels` | `XAI_API_KEY` |
| `blasto:github` | `getRepo`, `listIssues`, `createIssue`, `getUser`, `listPulls` | `GITHUB_TOKEN` |
| `blasto:linear` | `query`, `createIssue`, `getIssue` | `LINEAR_API_KEY` |
| `blasto:notion` | `getPage`, `queryDatabase`, `createPage`, `search` | `NOTION_TOKEN` |
| `blasto:hubspot` | `getContact`, `createContact`, `updateContact`, `listContacts` | `HUBSPOT_ACCESS_TOKEN` |
| `blasto:salesforce` | `query`, `getRecord`, `createRecord`, `updateRecord` | `SALESFORCE_ACCESS_TOKEN` and `SALESFORCE_INSTANCE_URL` |

Stripe `createCustomer`, `createPaymentIntent` and `createRefund` take a JSON object of text, numbers, true or false. Twilio `sendSms` takes the destination, the sender and the message.

Salesforce has no default address. Set `SALESFORCE_INSTANCE_URL` to your instance, such as `https://cafe.my.salesforce.com`.

Some modules share a name, such as `chat`, `query`, `sendEmail`, `createIssue` or `getUser`. Use [local names](stdlib.md) or import those in separate files.

All of these modules work in native programs, native servers and Cloudflare Workers. A native program uses `reqwest`. A Worker uses Cloudflare's `fetch`.

## Send a Slack message

```text
import { postMessage } from "blasto:slack";

function main(): void {
    console.log(postMessage("cafe", "Tea is ready"));
}
```

Give the program `SLACK_BOT_TOKEN` and run it. It prints Slack's JSON reply.

## Ask a model

`chat` and `messages` send the JSON body you write. They do not choose a model or write the prompt for you.

```text
import { chat } from "blasto:openai";

function main(): void {
    console.log(chat("{\"model\":\"gpt-4.1-mini\",\"messages\":[{\"role\":\"user\",\"content\":\"Name one tea.\"}]}"));
}
```

This is the AI step: the program sends that text to OpenAI and prints the reply. You still decide what to do with it.

See the [standard library](stdlib.md) for other modules, and [HTTP](http.md) if you need a service that is not in this list.
