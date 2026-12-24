//! `blasto:openai`: REST calls to OpenAI through the shared HTTP transport.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "openai",
    uses_http: false,
    functions: &[
        Function {
            name: "chat",
            rust: "blasto_openai_chat",
            inputs: &[Input::Text("bodyJson")],
        },
        Function {
            name: "embeddings",
            rust: "blasto_openai_embeddings",
            inputs: &[Input::Text("bodyJson")],
        },
        Function {
            name: "listModels",
            rust: "blasto_openai_list_models",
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
    options_type: "BlastoOpenaiOptions",
    renamed: &[("completions", "chat"), ("complete", "chat")],
    runtime: include_str!("openai.rs.template"),
    offline: include_str!("openai_offline.rs.template"),
    native: include_str!("openai_native.rs.template"),
    crates: include_str!("openai.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("openai_worker.rs.template"),
        javascript: include_str!("openai_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;
    include!("rest.rs.template");
    include!("openai.rs.template");
    include!("openai_worker.rs.template");
    include!("rest_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_worker_gets_names_of_variables_and_a_checked_path() {
        let none = BlastoOpenaiOptions::default;
        let data = message(blasto_openai_chat("{\"model\":\"gpt\"}".into(), none()));
        assert_eq!(data["module"], "openai");
        assert_eq!(data["action"], "chat");
        assert_eq!(data["method"], "POST");
        assert_eq!(data["tokenEnv"], "OPENAI_API_KEY");
        assert_eq!(data["baseEnv"], "OPENAI_API_BASE");
        assert_eq!(data["retries"], 2);
        let options = BlastoOpenaiOptions {
            token_env: Some("CAFE_TOKEN"),
            base_url_env: Some("CAFE_BASE"),
            max_retries: Some(0),
        };
        let data = message(blasto_openai_chat("{\"model\":\"gpt\"}".into(), options));
        assert_eq!(data["tokenEnv"], "CAFE_TOKEN");
        assert_eq!(data["baseEnv"], "CAFE_BASE");
        assert_eq!(data["retries"], 0);
    }

    #[test]
    fn bad_input_and_retries_give_a_reason() {
        let none = BlastoOpenaiOptions::default;
        let err = blasto_openai_chat("not-json".into(), none()).unwrap_err();
        assert!(err.contains("JSON"), "{err}");
        let options = BlastoOpenaiOptions {
            max_retries: Some(11),
            ..none()
        };
        let err = blasto_openai_chat("{\"model\":\"gpt\"}".into(), options).unwrap_err();
        assert!(err.contains("maxRetries"), "{err}");
    }
}
