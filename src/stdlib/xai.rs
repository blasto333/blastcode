//! `blasto:xai`: REST calls to xAI through the shared HTTP transport.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "xai",
    uses_http: false,
    functions: &[
        Function {
            name: "chat",
            rust: "blasto_xai_chat",
            inputs: &[Input::Text("bodyJson")],
        },
        Function {
            name: "listModels",
            rust: "blasto_xai_list_models",
            inputs: &[],
        },
    ],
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
    options_type: "BlastoXaiOptions",
    renamed: &[("completions", "chat"), ("complete", "chat")],
    runtime: include_str!("xai.rs.template"),
    offline: include_str!("xai_offline.rs.template"),
    native: include_str!("xai_native.rs.template"),
    crates: include_str!("xai.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("xai_worker.rs.template"),
        javascript: include_str!("xai_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;
    include!("rest.rs.template");
    include!("xai.rs.template");
    include!("xai_worker.rs.template");
    include!("rest_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_worker_gets_names_of_variables_and_a_checked_path() {
        let none = BlastoXaiOptions::default;
        let data = message(blasto_xai_chat("{\"model\":\"grok\"}".into(), none()));
        assert_eq!(data["module"], "xai");
        assert_eq!(data["action"], "chat");
        assert_eq!(data["method"], "POST");
        assert_eq!(data["tokenEnv"], "XAI_API_KEY");
        assert_eq!(data["baseEnv"], "XAI_API_BASE");
        assert_eq!(data["retries"], 2);
        let options = BlastoXaiOptions {
            token_env: Some("CAFE_TOKEN"),
            base_url_env: Some("CAFE_BASE"),
            max_retries: Some(0),
        };
        let data = message(blasto_xai_chat("{\"model\":\"grok\"}".into(), options));
        assert_eq!(data["tokenEnv"], "CAFE_TOKEN");
        assert_eq!(data["baseEnv"], "CAFE_BASE");
        assert_eq!(data["retries"], 0);
    }

    #[test]
    fn bad_input_and_retries_give_a_reason() {
        let none = BlastoXaiOptions::default;
        let err = blasto_xai_chat("not-json".into(), none()).unwrap_err();
        assert!(err.contains("JSON"), "{err}");
        let options = BlastoXaiOptions {
            max_retries: Some(11),
            ..none()
        };
        let err = blasto_xai_chat("{\"model\":\"grok\"}".into(), options).unwrap_err();
        assert!(err.contains("maxRetries"), "{err}");
    }
}
