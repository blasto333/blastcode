//! `blasto:cloudinary`: Cloudinary through the portable HTTP client.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "cloudinary",
    uses_http: true,
    functions: &[
        Function {
            name: "upload",
            rust: "blasto_cloudinary_upload",
            inputs: &[Input::Text("id"), Input::Text("json")],
        },
        Function {
            name: "getResource",
            rust: "blasto_cloudinary_get_resource",
            inputs: &[Input::Text("id"), Input::Text("id2")],
        },
        Function {
            name: "deleteResource",
            rust: "blasto_cloudinary_delete_resource",
            inputs: &[Input::Text("id"), Input::Text("id2"), Input::Text("json")],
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
    ],
    options_type: "BlastoCloudinaryOptions",
    renamed: &[],
    runtime: include_str!("cloudinary.rs.template"),
    offline: include_str!("cloudinary_offline.rs.template"),
    native: include_str!("cloudinary_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("cloudinary_worker.rs.template"),
        javascript: "",
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("http.rs.template");
    include!("sdkrest.rs.template");
    include!("cloudinary.rs.template");
    include!("cloudinary_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {
        Err("the network is off in tests".into())
    }

    #[test]
    fn every_call_stays_offline_and_rejects_bad_input() {
        let none = BlastoCloudinaryOptions::default;
        assert_eq!(
            blasto_cloudinary_upload("abc123".into(), r#"{"ok":true}"#.into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_cloudinary_upload("bad id".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert!(
            blasto_cloudinary_upload("abc123".into(), "not-json".into(), none())
                .unwrap_err()
                .contains("JSON")
        );
        assert_eq!(
            blasto_cloudinary_get_resource("abc123".into(), "folder/today".into(), none())
                .unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_cloudinary_get_resource("bad id".into(), "folder/today".into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert!(
            blasto_cloudinary_get_resource("abc123".into(), "../today".into(), none())
                .unwrap_err()
                .contains("resource name")
        );
        assert_eq!(
            blasto_cloudinary_delete_resource(
                "abc123".into(),
                "folder/today".into(),
                r#"{"ok":true}"#.into(),
                none()
            )
            .unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_cloudinary_delete_resource(
            "bad id".into(),
            "folder/today".into(),
            r#"{"ok":true}"#.into(),
            none()
        )
        .unwrap_err()
        .contains("use an id"));
        assert!(blasto_cloudinary_delete_resource(
            "abc123".into(),
            "../today".into(),
            r#"{"ok":true}"#.into(),
            none()
        )
        .unwrap_err()
        .contains("resource name"));
        assert!(blasto_cloudinary_delete_resource(
            "abc123".into(),
            "folder/today".into(),
            "not-json".into(),
            none()
        )
        .unwrap_err()
        .contains("JSON"));
        let _ = none;
    }
}
