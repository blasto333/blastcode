//! `blasto:sentry`: error reports through the Sentry API.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "sentry",
    uses_http: false,
    functions: &[
        Function {
            name: "capture",
            rust: "blasto_sentry_capture",
            inputs: &[Input::Text("message")],
        },
        Function {
            name: "event",
            rust: "blasto_sentry_event",
            inputs: &[Input::Text("body")],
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
    options_type: "BlastoSentryOptions",
    renamed: &[("captureMessage", "capture")],
    runtime: include_str!("sentry.rs.template"),
    offline: include_str!("sentry_offline.rs.template"),
    native: include_str!("sentry_native.rs.template"),
    crates: include_str!("sentry.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("sentry_worker.rs.template"),
        javascript: include_str!("sentry_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("sentry.rs.template");
    include!("sentry_worker.rs.template");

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
        let none = BlastoSentryOptions::default();
        let data = message(blasto_sentry_capture("message".into(), none));
        assert_eq!(data["module"], "sentry");
        assert_eq!(data["action"], "capture");
        assert!(!data["path"].as_str().unwrap().is_empty());
        assert_eq!(data["endpoint"], "SENTRY_URL");
        assert_eq!(data["token"], "SENTRY_TOKEN");
    }

    #[test]
    fn empty_names_and_missing_items_give_a_reason() {
        let none = BlastoSentryOptions::default;
        assert!(blasto_sentry_plain("", "name").is_err());
        let missing = blasto_sentry_capture("missing".into(), none());
        assert!(missing.unwrap_err().contains("nothing was found"));
    }
}
