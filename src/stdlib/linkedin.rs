//! `blasto:linkedin`: Read a profile and publish a short post.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "linkedin",
    uses_http: false,
    functions: &[
        Function {
            name: "getProfile",
            rust: "blasto_linkedin_get_profile",
            inputs: &[],
        },
        Function {
            name: "createPost",
            rust: "blasto_linkedin_create_post",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "getPost",
            rust: "blasto_linkedin_get_post",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "deletePost",
            rust: "blasto_linkedin_delete_post",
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
    options_type: "BlastoLinkedinOptions",
    renamed: &[],
    runtime: include_str!("linkedin.rs.template"),
    offline: include_str!("linkedin_offline.rs.template"),
    native: include_str!("linkedin_native.rs.template"),
    crates: include_str!("linkedin.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("linkedin_worker.rs.template"),
        javascript: include_str!("linkedin_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("linkedin.rs.template");
    include!("linkedin_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_linkedin_get_profile(Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "linkedin");
        assert_eq!(data["token"], "LINKEDIN_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_linkedin_get_post("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
