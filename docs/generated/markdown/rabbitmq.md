# blasto:rabbitmq

Publish and read messages on a RabbitMQ queue.

Example: `publish("orders", "Tea")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## publish

`publish(queue: string, message: string): string`

Send a message to a queue and return OK.

Example: `publish("orders", "Tea")`

## get

`get(queue: string): string`

Read one waiting message from a queue.

Example: `get("orders")`
