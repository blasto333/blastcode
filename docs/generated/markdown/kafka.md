# blasto:kafka

Send and read messages on a Kafka topic.

Example: `produce("orders", "Tea")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## produce

`produce(topic: string, message: string): string`

Send a message to a topic and return OK.

Example: `produce("orders", "Tea")`

## consume

`consume(topic: string): string`

Read waiting messages from a topic as a JSON list.

Example: `consume("orders")`
