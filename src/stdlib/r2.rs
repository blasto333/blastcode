//! `blasto:r2`: objects in Cloudflare R2 through the S3 client, or a binding on Workers.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "r2",
    uses_http: false,
    functions: &[
        Function {
            name: "get",
            rust: "blasto_r2_get",
            inputs: &[Input::Text("key")],
        },
        Function {
            name: "put",
            rust: "blasto_r2_put",
            inputs: &[Input::Text("key"), Input::Text("body")],
        },
        Function {
            name: "delete",
            rust: "blasto_r2_delete",
            inputs: &[Input::Text("key")],
        },
    ],
    options: &[
        OptionField {
            name: "urlEnv",
            rust: "url_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "restEnv",
            rust: "rest_env",
            kind: OptionKind::Env,
        },
    ],
    options_type: "BlastoR2Options",
    renamed: &[
        ("getObject", "get"),
        ("putObject", "put"),
        ("deleteObject", "delete"),
    ],
    runtime: include_str!("r2.rs.template"),
    offline: include_str!("r2_offline.rs.template"),
    native: include_str!("r2_native.rs.template"),
    crates: include_str!("r2.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("r2_worker.rs.template"),
        javascript: include_str!("r2_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("r2.rs.template");
    include!("r2_worker.rs.template");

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
    fn a_call_names_the_key() {
        let none = BlastoR2Options::default();
        let data = message(blasto_r2_get("today.txt".into(), none));
        assert_eq!(data["module"], "r2");
        assert_eq!(data["action"], "get");
        assert_eq!(data["target"], "today.txt");
    }

    #[test]
    fn empty_names_give_a_reason() {
        let none = BlastoR2Options::default;
        assert!(blasto_r2_get("".into(), none()).is_err());
        let missing = blasto_r2_get("missing".into(), none());
        assert!(missing.unwrap_err().contains("nothing was found"));
    }
}
