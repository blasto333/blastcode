//! `blasto:rabbitmq`: RabbitMQ through a native client, or REST on Workers.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "rabbitmq",
    uses_http: false,
    functions: &[
        Function {
            name: "publish",
            rust: "blasto_rabbitmq_publish",
            inputs: &[Input::Text("queue"), Input::Text("message")],
        },
        Function {
            name: "get",
            rust: "blasto_rabbitmq_get",
            inputs: &[Input::Text("queue")],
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
    options_type: "BlastoRabbitmqOptions",
    renamed: &[("send", "publish"), ("receive", "get")],
    runtime: include_str!("rabbitmq.rs.template"),
    offline: include_str!("rabbitmq_offline.rs.template"),
    native: include_str!("rabbitmq_native.rs.template"),
    crates: include_str!("rabbitmq.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("rabbitmq_worker.rs.template"),
        javascript: include_str!("rabbitmq_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("rabbitmq.rs.template");
    include!("rabbitmq_worker.rs.template");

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
        let none = BlastoRabbitmqOptions::default();
        let data = message(blasto_rabbitmq_publish("orders".into(), "Tea".into(), none));
        assert_eq!(data["module"], "rabbitmq");
        assert_eq!(data["action"], "publish");
        assert_eq!(data["target"], "orders");
    }

    #[test]
    fn empty_names_give_a_reason() {
        let none = BlastoRabbitmqOptions::default;
        assert!(blasto_rabbitmq_plain("", "name").is_err());
        let missing = blasto_rabbitmq_publish("missing".into(), "Tea".into(), none());
        assert!(missing.unwrap_err().contains("nothing was found"));
    }
}
