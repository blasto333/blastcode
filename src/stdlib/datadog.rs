//! `blasto:datadog`: metrics, logs and events through the Datadog API.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "datadog",
    uses_http: false,
    functions: &[
        Function {
            name: "metric",
            rust: "blasto_datadog_metric",
            inputs: &[Input::Text("name"), Input::Text("value")],
        },
        Function {
            name: "log",
            rust: "blasto_datadog_log",
            inputs: &[Input::Text("message")],
        },
        Function {
            name: "event",
            rust: "blasto_datadog_event",
            inputs: &[Input::Text("title"), Input::Text("text")],
        },
    ],
    options: &[
        OptionField {
            name: "endpointEnv",
            rust: "endpoint_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "tokenEnv",
            rust: "token_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "extraEnv",
            rust: "extra_env",
            kind: OptionKind::Env,
        },
    ],
    options_type: "BlastoDatadogOptions",
    renamed: &[("sendMetric", "metric"), ("sendLog", "log")],
    runtime: include_str!("datadog.rs.template"),
    offline: include_str!("datadog_offline.rs.template"),
    native: include_str!("datadog_native.rs.template"),
    crates: include_str!("datadog.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("datadog_worker.rs.template"),
        javascript: include_str!("datadog_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("datadog.rs.template");
    include!("datadog_worker.rs.template");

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
    fn a_call_names_its_variables_and_path() {
        let none = BlastoDatadogOptions::default();
        let data = message(blasto_datadog_metric("name".into(), "3".into(), none));
        assert_eq!(data["module"], "datadog");
        assert_eq!(data["action"], "metric");
        assert!(!data["path"].as_str().unwrap().is_empty());
        assert_eq!(data["endpoint"], "DATADOG_URL");
        assert_eq!(data["token"], "DATADOG_API_KEY");
    }

    #[test]
    fn empty_names_and_missing_items_give_a_reason() {
        let none = BlastoDatadogOptions::default;
        assert!(blasto_datadog_plain("", "name").is_err());
        assert!(blasto_datadog_metric("cups".into(), "Tea".into(), none()).is_err());
        let missing = blasto_datadog_metric("missing".into(), "3".into(), none());
        assert!(missing.unwrap_err().contains("nothing was found"));
    }
}
