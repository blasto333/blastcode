//! `blasto:sqs`: Amazon SQS through the AWS SDK, or signed REST on Workers.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "sqs",
    uses_http: false,
    functions: &[
        Function {
            name: "send",
            rust: "blasto_sqs_send_message",
            inputs: &[Input::Text("queueUrl"), Input::Text("message")],
        },
        Function {
            name: "receive",
            rust: "blasto_sqs_receive",
            inputs: &[Input::Text("queueUrl")],
        },
        Function {
            name: "delete",
            rust: "blasto_sqs_delete",
            inputs: &[Input::Text("queueUrl"), Input::Text("receipt")],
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
    options_type: "BlastoSqsOptions",
    renamed: &[
        ("sendMessage", "send"),
        ("receiveMessage", "receive"),
        ("deleteMessage", "delete"),
    ],
    runtime: include_str!("sqs.rs.template"),
    offline: include_str!("sqs_offline.rs.template"),
    native: include_str!("sqs_native.rs.template"),
    crates: include_str!("sqs.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("sqs_worker.rs.template"),
        javascript: include_str!("sqs_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("sqs.rs.template");
    include!("sqs_worker.rs.template");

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
    fn a_call_names_the_queue_and_message() {
        let none = BlastoSqsOptions::default();
        let data = message(blasto_sqs_send_message(
            "https://sqs.us-east-1.amazonaws.com/1/orders".into(),
            "Tea".into(),
            none,
        ));
        assert_eq!(data["module"], "sqs");
        assert_eq!(data["action"], "send");
        assert_eq!(data["body"], "Tea");
    }

    #[test]
    fn empty_names_give_a_reason() {
        let none = BlastoSqsOptions::default;
        assert!(blasto_sqs_receive("".into(), none()).is_err());
        let missing = blasto_sqs_receive("missing".into(), none());
        assert!(missing.unwrap_err().contains("nothing was found"));
    }
}
