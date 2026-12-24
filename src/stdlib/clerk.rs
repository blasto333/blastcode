//! `blasto:clerk`: users through the Clerk Backend API.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "clerk",
    uses_http: false,
    functions: &[
        Function {
            name: "getUser",
            rust: "blasto_clerk_get_user",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "listUsers",
            rust: "blasto_clerk_list_users",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "createUser",
            rust: "blasto_clerk_create_user",
            inputs: &[Input::Text("body")],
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
    options_type: "BlastoClerkOptions",
    renamed: &[("user", "getUser")],
    runtime: include_str!("clerk.rs.template"),
    offline: include_str!("clerk_offline.rs.template"),
    native: include_str!("clerk_native.rs.template"),
    crates: include_str!("clerk.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("clerk_worker.rs.template"),
        javascript: include_str!("clerk_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("clerk.rs.template");
    include!("clerk_worker.rs.template");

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
        let none = BlastoClerkOptions::default();
        let data = message(blasto_clerk_get_user("id".into(), none));
        assert_eq!(data["module"], "clerk");
        assert_eq!(data["action"], "getUser");
        assert!(!data["path"].as_str().unwrap().is_empty());
        assert_eq!(data["endpoint"], "CLERK_API_URL");
        assert_eq!(data["token"], "CLERK_SECRET_KEY");
    }

    #[test]
    fn empty_names_and_missing_items_give_a_reason() {
        let none = BlastoClerkOptions::default;
        assert!(blasto_clerk_plain("", "name").is_err());
        let missing = blasto_clerk_get_user("missing".into(), none());
        assert!(missing.unwrap_err().contains("nothing was found"));
    }
}
