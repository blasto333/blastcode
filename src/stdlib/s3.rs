//! `blasto:s3`: objects in Amazon S3 through the AWS SDK, or signed REST on Workers.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "s3",
    uses_http: false,
    functions: &[
        Function {
            name: "get",
            rust: "blasto_s3_get",
            inputs: &[Input::Text("bucket"), Input::Text("key")],
        },
        Function {
            name: "put",
            rust: "blasto_s3_put",
            inputs: &[
                Input::Text("bucket"),
                Input::Text("key"),
                Input::Text("body"),
            ],
        },
        Function {
            name: "delete",
            rust: "blasto_s3_delete",
            inputs: &[Input::Text("bucket"), Input::Text("key")],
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
    options_type: "BlastoS3Options",
    renamed: &[
        ("getObject", "get"),
        ("putObject", "put"),
        ("deleteObject", "delete"),
    ],
    runtime: include_str!("s3.rs.template"),
    offline: include_str!("s3_offline.rs.template"),
    native: include_str!("s3_native.rs.template"),
    crates: include_str!("s3.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("s3_worker.rs.template"),
        javascript: include_str!("s3_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("s3.rs.template");
    include!("s3_worker.rs.template");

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
    fn a_call_names_the_bucket_and_key() {
        let none = BlastoS3Options::default();
        let data = message(blasto_s3_get("cafe-menu".into(), "today.txt".into(), none));
        assert_eq!(data["module"], "s3");
        assert_eq!(data["action"], "get");
        assert_eq!(data["target"], "cafe-menu");
        assert_eq!(data["key"], "today.txt");
    }

    #[test]
    fn empty_names_give_a_reason() {
        let none = BlastoS3Options::default;
        assert!(blasto_s3_get("".into(), "today.txt".into(), none()).is_err());
        let missing = blasto_s3_get("missing".into(), "today.txt".into(), none());
        assert!(missing.unwrap_err().contains("nothing was found"));
    }
}
