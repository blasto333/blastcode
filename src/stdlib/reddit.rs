//! `blasto:reddit`: Read a subreddit and submit a post.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "reddit",
    uses_http: false,
    functions: &[
        Function {
            name: "listPosts",
            rust: "blasto_reddit_list_posts",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "getPost",
            rust: "blasto_reddit_get_post",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "submitPost",
            rust: "blasto_reddit_submit_post",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "comment",
            rust: "blasto_reddit_comment",
            inputs: &[Input::Text("json")],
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
    options_type: "BlastoRedditOptions",
    renamed: &[],
    runtime: include_str!("reddit.rs.template"),
    offline: include_str!("reddit_offline.rs.template"),
    native: include_str!("reddit_native.rs.template"),
    crates: include_str!("reddit.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("reddit_worker.rs.template"),
        javascript: include_str!("reddit_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("reddit.rs.template");
    include!("reddit_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_reddit_list_posts("tea".into(), Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "reddit");
        assert_eq!(data["token"], "REDDIT_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_reddit_get_post("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
