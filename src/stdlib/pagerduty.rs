//! `blasto:pagerduty`: alerts through the PagerDuty Events API.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "pagerduty",
    uses_http: false,
    functions: &[
        Function {
            name: "trigger",
            rust: "blasto_pagerduty_trigger",
            inputs: &[Input::Text("summary")],
        },
        Function {
            name: "resolve",
            rust: "blasto_pagerduty_resolve",
            inputs: &[Input::Text("dedupKey")],
        },
        Function {
            name: "acknowledge",
            rust: "blasto_pagerduty_acknowledge",
            inputs: &[Input::Text("dedupKey")],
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
    options_type: "BlastoPagerdutyOptions",
    renamed: &[("alert", "trigger")],
    runtime: include_str!("pagerduty.rs.template"),
    offline: include_str!("pagerduty_offline.rs.template"),
    native: include_str!("pagerduty_native.rs.template"),
    crates: include_str!("pagerduty.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("pagerduty_worker.rs.template"),
        javascript: include_str!("pagerduty_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("pagerduty.rs.template");
    include!("pagerduty_worker.rs.template");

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
        let none = BlastoPagerdutyOptions::default();
        let data = message(blasto_pagerduty_trigger("summary".into(), none));
        assert_eq!(data["module"], "pagerduty");
        assert_eq!(data["action"], "trigger");
        assert!(!data["path"].as_str().unwrap().is_empty());
        assert_eq!(data["endpoint"], "PAGERDUTY_URL");
        assert_eq!(data["token"], "PAGERDUTY_TOKEN");
    }

    #[test]
    fn empty_names_and_missing_items_give_a_reason() {
        let none = BlastoPagerdutyOptions::default;
        assert!(blasto_pagerduty_plain("", "name").is_err());
        let missing = blasto_pagerduty_trigger("missing".into(), none());
        assert!(missing.unwrap_err().contains("nothing was found"));
    }
}
