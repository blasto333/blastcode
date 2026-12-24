//! `blasto:meta`: Read a Page feed and publish a post.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "meta",
    uses_http: false,
    functions: &[
        Function {
            name: "listPosts",
            rust: "blasto_meta_list_posts",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "getPost",
            rust: "blasto_meta_get_post",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "createPost",
            rust: "blasto_meta_create_post",
            inputs: &[Input::Text("id"), Input::Text("json")],
        },
        Function {
            name: "deletePost",
            rust: "blasto_meta_delete_post",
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
    options_type: "BlastoMetaOptions",
    renamed: &[],
    runtime: include_str!("meta.rs.template"),
    offline: include_str!("meta_offline.rs.template"),
    native: include_str!("meta_native.rs.template"),
    crates: include_str!("meta.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("meta_worker.rs.template"),
        javascript: include_str!("meta_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("meta.rs.template");
    include!("meta_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_meta_list_posts("abc123".into(), Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "meta");
        assert_eq!(data["token"], "META_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_meta_list_posts("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
