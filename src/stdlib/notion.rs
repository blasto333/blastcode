//! `blasto:notion`: REST calls to Notion through the shared HTTP transport.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "notion",
    uses_http: false,
    functions: &[
        Function {
            name: "getPage",
            rust: "blasto_notion_get_page",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "queryDatabase",
            rust: "blasto_notion_query_database",
            inputs: &[Input::Text("id"), Input::Text("bodyJson")],
        },
        Function {
            name: "createPage",
            rust: "blasto_notion_create_page",
            inputs: &[Input::Text("bodyJson")],
        },
        Function {
            name: "search",
            rust: "blasto_notion_search",
            inputs: &[Input::Text("bodyJson")],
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
    options_type: "BlastoNotionOptions",
    renamed: &[("page", "getPage")],
    runtime: include_str!("notion.rs.template"),
    offline: include_str!("notion_offline.rs.template"),
    native: include_str!("notion_native.rs.template"),
    crates: include_str!("notion.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("notion_worker.rs.template"),
        javascript: include_str!("notion_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;
    include!("rest.rs.template");
    include!("notion.rs.template");
    include!("notion_worker.rs.template");
    include!("rest_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_worker_gets_names_of_variables_and_a_checked_path() {
        let none = BlastoNotionOptions::default;
        let data = message(blasto_notion_get_page("page123".into(), none()));
        assert_eq!(data["module"], "notion");
        assert_eq!(data["action"], "getPage");
        assert_eq!(data["method"], "GET");
        assert_eq!(data["tokenEnv"], "NOTION_TOKEN");
        assert_eq!(data["baseEnv"], "NOTION_API_BASE");
        assert_eq!(data["retries"], 2);
        let options = BlastoNotionOptions {
            token_env: Some("CAFE_TOKEN"),
            base_url_env: Some("CAFE_BASE"),
            max_retries: Some(0),
        };
        let data = message(blasto_notion_get_page("page123".into(), options));
        assert_eq!(data["tokenEnv"], "CAFE_TOKEN");
        assert_eq!(data["baseEnv"], "CAFE_BASE");
        assert_eq!(data["retries"], 0);
    }

    #[test]
    fn bad_input_and_retries_give_a_reason() {
        let none = BlastoNotionOptions::default;
        let err = blasto_notion_get_page("../x".into(), none()).unwrap_err();
        assert!(err.contains("id"), "{err}");
        let options = BlastoNotionOptions {
            max_retries: Some(11),
            ..none()
        };
        let err = blasto_notion_get_page("page123".into(), options).unwrap_err();
        assert!(err.contains("maxRetries"), "{err}");
    }
}
