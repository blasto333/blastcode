//! `blasto:kafka`: Kafka through a native client, or REST on Workers.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "kafka",
    uses_http: false,
    functions: &[
        Function {
            name: "produce",
            rust: "blasto_kafka_produce",
            inputs: &[Input::Text("topic"), Input::Text("message")],
        },
        Function {
            name: "consume",
            rust: "blasto_kafka_consume",
            inputs: &[Input::Text("topic")],
        },
    ],
    options: &[
        OptionField {
            name: "urlEnv",
            rust: "url_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "restEnv",
            rust: "rest_env",
            kind: OptionKind::Env,
        },
    ],
    options_type: "BlastoKafkaOptions",
    renamed: &[("send", "produce"), ("read", "consume")],
    runtime: include_str!("kafka.rs.template"),
    offline: include_str!("kafka_offline.rs.template"),
    native: include_str!("kafka_native.rs.template"),
    crates: include_str!("kafka.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("kafka_worker.rs.template"),
        javascript: include_str!("kafka_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("kafka.rs.template");
    include!("kafka_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        if request.contains("missing") {
            return Err("HTTP 404".into());
        }
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_call_names_its_queue_and_message() {
        let none = BlastoKafkaOptions::default();
        let data = message(blasto_kafka_produce("orders".into(), "Tea".into(), none));
        assert_eq!(data["module"], "kafka");
        assert_eq!(data["action"], "produce");
        assert_eq!(data["target"], "orders");
    }

    #[test]
    fn empty_names_give_a_reason() {
        let none = BlastoKafkaOptions::default;
        assert!(blasto_kafka_plain("", "name").is_err());
        let missing = blasto_kafka_produce("missing".into(), "Tea".into(), none());
        assert!(missing.unwrap_err().contains("nothing was found"));
    }
}
