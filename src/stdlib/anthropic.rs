//! `blasto:anthropic`: REST calls to Anthropic through the shared HTTP transport.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "anthropic",
    uses_http: false,
    functions: &[Function {
        name: "messages",
        rust: "blasto_anthropic_messages",
        inputs: &[Input::Text("bodyJson")],
    }],
    options: &[
        OptionField {
            name: "tokenEnv",
            rust: "token_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "baseUrlEnv",
            rust: "base_url_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "maxRetries",
            rust: "max_retries",
            kind: OptionKind::Count,
        },
    ],
    options_type: "BlastoAnthropicOptions",
    renamed: &[("chat", "messages"), ("complete", "messages")],
    runtime: include_str!("anthropic.rs.template"),
    offline: include_str!("anthropic_offline.rs.template"),
    native: include_str!("anthropic_native.rs.template"),
    crates: include_str!("anthropic.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("anthropic_worker.rs.template"),
        javascript: include_str!("anthropic_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;
    include!("rest.rs.template");
    include!("anthropic.rs.template");
    include!("anthropic_worker.rs.template");
    include!("rest_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_worker_gets_names_of_variables_and_a_checked_path() {
        let none = BlastoAnthropicOptions::default;
        let data = message(blasto_anthropic_messages(
            "{\"model\":\"claude\"}".into(),
            none(),
        ));
        assert_eq!(data["module"], "anthropic");
        assert_eq!(data["action"], "messages");
        assert_eq!(data["method"], "POST");
        assert_eq!(data["tokenEnv"], "ANTHROPIC_API_KEY");
        assert_eq!(data["baseEnv"], "ANTHROPIC_API_BASE");
        assert_eq!(data["retries"], 2);
        let options = BlastoAnthropicOptions {
            token_env: Some("CAFE_TOKEN"),
            base_url_env: Some("CAFE_BASE"),
            max_retries: Some(0),
        };
        let data = message(blasto_anthropic_messages(
            "{\"model\":\"claude\"}".into(),
            options,
        ));
        assert_eq!(data["tokenEnv"], "CAFE_TOKEN");
        assert_eq!(data["baseEnv"], "CAFE_BASE");
        assert_eq!(data["retries"], 0);
    }

    #[test]
    fn bad_input_and_retries_give_a_reason() {
        let none = BlastoAnthropicOptions::default;
        let err = blasto_anthropic_messages("not-json".into(), none()).unwrap_err();
        assert!(err.contains("JSON"), "{err}");
        let options = BlastoAnthropicOptions {
            max_retries: Some(11),
            ..none()
        };
        let err = blasto_anthropic_messages("{\"model\":\"claude\"}".into(), options).unwrap_err();
        assert!(err.contains("maxRetries"), "{err}");
    }
}
