//! `blasto:firebase`: documents through the Firebase REST API.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "firebase",
    uses_http: false,
    functions: &[
        Function {
            name: "get",
            rust: "blasto_firebase_get",
            inputs: &[Input::Text("path")],
        },
        Function {
            name: "set",
            rust: "blasto_firebase_set",
            inputs: &[Input::Text("path"), Input::Text("document")],
        },
        Function {
            name: "remove",
            rust: "blasto_firebase_remove",
            inputs: &[Input::Text("path")],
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
    options_type: "BlastoFirebaseOptions",
    renamed: &[("delete", "remove"), ("read", "get")],
    runtime: include_str!("firebase.rs.template"),
    offline: include_str!("firebase_offline.rs.template"),
    native: include_str!("firebase_native.rs.template"),
    crates: include_str!("firebase.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("firebase_worker.rs.template"),
        javascript: include_str!("firebase_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("firebase.rs.template");
    include!("firebase_worker.rs.template");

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
        let none = BlastoFirebaseOptions::default();
        let data = message(blasto_firebase_get("path".into(), none));
        assert_eq!(data["module"], "firebase");
        assert_eq!(data["action"], "get");
        assert_eq!(data["path"], "/path.json");
        assert_eq!(data["endpoint"], "FIREBASE_URL");
        assert_eq!(data["token"], "FIREBASE_TOKEN");
    }

    #[test]
    fn empty_names_and_missing_items_give_a_reason() {
        let none = BlastoFirebaseOptions::default;
        assert!(blasto_firebase_plain("", "name").is_err());
        let missing = blasto_firebase_get("missing".into(), none());
        assert!(missing.unwrap_err().contains("nothing was found"));
    }
}
