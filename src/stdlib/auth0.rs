//! `blasto:auth0`: users through the Auth0 Management API.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "auth0",
    uses_http: false,
    functions: &[
        Function {
            name: "getUser",
            rust: "blasto_auth0_get_user",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "createUser",
            rust: "blasto_auth0_create_user",
            inputs: &[Input::Text("body")],
        },
        Function {
            name: "listUsers",
            rust: "blasto_auth0_list_users",
            inputs: &[Input::Text("query")],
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
    options_type: "BlastoAuth0Options",
    renamed: &[("user", "getUser")],
    runtime: include_str!("auth0.rs.template"),
    offline: include_str!("auth0_offline.rs.template"),
    native: include_str!("auth0_native.rs.template"),
    crates: include_str!("auth0.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("auth0_worker.rs.template"),
        javascript: include_str!("auth0_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("auth0.rs.template");
    include!("auth0_worker.rs.template");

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
        let none = BlastoAuth0Options::default();
        let data = message(blasto_auth0_get_user("id".into(), none));
        assert_eq!(data["module"], "auth0");
        assert_eq!(data["action"], "getUser");
        assert!(!data["path"].as_str().unwrap().is_empty());
        assert_eq!(data["endpoint"], "AUTH0_DOMAIN");
        assert_eq!(data["token"], "AUTH0_TOKEN");
    }

    #[test]
    fn empty_names_and_missing_items_give_a_reason() {
        let none = BlastoAuth0Options::default;
        assert!(blasto_auth0_plain("", "name").is_err());
        let missing = blasto_auth0_get_user("missing".into(), none());
        assert!(missing.unwrap_err().contains("nothing was found"));
    }
}
