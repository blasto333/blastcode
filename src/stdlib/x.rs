//! `blasto:x`: Search posts and publish a short update.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "x",
    uses_http: false,
    functions: &[
        Function {
            name: "searchPosts",
            rust: "blasto_x_search_posts",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "getPost",
            rust: "blasto_x_get_post",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "createPost",
            rust: "blasto_x_create_post",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "deletePost",
            rust: "blasto_x_delete_post",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "getUser",
            rust: "blasto_x_get_user",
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
            name: "urlEnv",
            rust: "url_env",
            kind: OptionKind::Env,
        },
    ],
    options_type: "BlastoXOptions",
    renamed: &[],
    runtime: include_str!("x.rs.template"),
    offline: include_str!("x_offline.rs.template"),
    native: include_str!("x_native.rs.template"),
    crates: include_str!("x.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("x_worker.rs.template"),
        javascript: include_str!("x_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("x.rs.template");
    include!("x_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_x_search_posts("tea".into(), Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "x");
        assert_eq!(data["token"], "X_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_x_get_post("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
