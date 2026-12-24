# Kafka

**Source preview.** Your café sends each order to a Kafka topic so another program can cook it. This program writes one message.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Send an order

Save this program as `order.blasto`.

```text
import { produce } from "blasto:kafka";

function main(): void {
    console.log(produce("orders", "Tea"));
}
```

```sh
target/release/blasto build order.blasto -o order
export KAFKA_BROKERS='127.0.0.1:9092'
./order
```

It prints `OK`. For a Worker or a local test, set `KAFKA_REST_URL` to a REST gateway.

## Where it runs

Native programs use `rskafka`. Workers call the REST gateway. `blasto test` stays offline.

## Function reference

| Function | Result |
| --- | --- |
| `produce(topic, message)` | `OK` when Kafka accepts the message. |
| `consume(topic)` | Waiting messages as a JSON list of text. |
