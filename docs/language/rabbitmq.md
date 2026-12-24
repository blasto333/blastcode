# RabbitMQ

**Source preview.** Your café puts each order on a RabbitMQ queue. This program publishes one message.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Send an order

Save this program as `order.blasto`.

```text
import { publish } from "blasto:rabbitmq";

function main(): void {
    console.log(publish("orders", "Tea"));
}
```

```sh
target/release/blasto build order.blasto -o order
export RABBITMQ_URL='amqp://127.0.0.1:5672'
./order
```

It prints `OK`. For a Worker or a local test, set `RABBITMQ_REST_URL`.

## Where it runs

Native programs use `lapin`. Workers call the REST gateway. `blasto test` stays offline.

## Function reference

| Function | Result |
| --- | --- |
| `publish(queue, message)` | `OK` when the queue accepts the message. |
| `get(queue)` | The next message, or a failure if none is waiting. |
