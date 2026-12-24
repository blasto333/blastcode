//! `blasto:linear`: REST calls to Linear through the shared HTTP transport.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "linear",
    uses_http: false,
    functions: &[
        Function {
            name: "query",
            rust: "blasto_linear_query",
            inputs: &[Input::Text("bodyJson")],
        },
        Function {
            name: "createIssue",
            rust: "blasto_linear_create_issue",
            inputs: &[Input::Text("issueJson")],
        },
        Function {
            name: "getIssue",
            rust: "blasto_linear_get_issue",
            inputs: &[Input::Text("id")],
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
    options_type: "BlastoLinearOptions",
    renamed: &[("graphql", "query")],
    runtime: include_str!("linear.rs.template"),
    offline: include_str!("linear_offline.rs.template"),
    native: include_str!("linear_native.rs.template"),
    crates: include_str!("linear.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("linear_worker.rs.template"),
        javascript: include_str!("linear_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;
    include!("rest.rs.template");
    include!("linear.rs.template");
    include!("linear_worker.rs.template");
    include!("rest_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_worker_gets_names_of_variables_and_a_checked_path() {
        let none = BlastoLinearOptions::default;
        let data = message(blasto_linear_query(
            "{\"query\":\"{ viewer { id } }\"}".into(),
            none(),
        ));
        assert_eq!(data["module"], "linear");
        assert_eq!(data["action"], "query");
        assert_eq!(data["method"], "POST");
        assert_eq!(data["tokenEnv"], "LINEAR_API_KEY");
        assert_eq!(data["baseEnv"], "LINEAR_API_BASE");
        assert_eq!(data["retries"], 2);
        let options = BlastoLinearOptions {
            token_env: Some("CAFE_TOKEN"),
            base_url_env: Some("CAFE_BASE"),
            max_retries: Some(0),
        };
        let data = message(blasto_linear_query(
            "{\"query\":\"{ viewer { id } }\"}".into(),
            options,
        ));
        assert_eq!(data["tokenEnv"], "CAFE_TOKEN");
        assert_eq!(data["baseEnv"], "CAFE_BASE");
        assert_eq!(data["retries"], 0);
    }

    #[test]
    fn bad_input_and_retries_give_a_reason() {
        let none = BlastoLinearOptions::default;
        let err = blasto_linear_get_issue("../x".into(), none()).unwrap_err();
        assert!(err.contains("id"), "{err}");
        let options = BlastoLinearOptions {
            max_retries: Some(11),
            ..none()
        };
        let err =
            blasto_linear_query("{\"query\":\"{ viewer { id } }\"}".into(), options).unwrap_err();
        assert!(err.contains("maxRetries"), "{err}");
    }
}
