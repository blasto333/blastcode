//! `blasto:cloudkit`: CloudKit through the portable HTTP client.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "cloudkit",
    uses_http: true,
    functions: &[
        Function {
            name: "queryRecords",
            rust: "blasto_cloudkit_query_records",
            inputs: &[Input::Text("id"), Input::Text("json")],
        },
        Function {
            name: "lookupRecords",
            rust: "blasto_cloudkit_lookup_records",
            inputs: &[Input::Text("id"), Input::Text("json")],
        },
        Function {
            name: "modifyRecords",
            rust: "blasto_cloudkit_modify_records",
            inputs: &[Input::Text("id"), Input::Text("json")],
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
    options_type: "BlastoCloudkitOptions",
    renamed: &[],
    runtime: include_str!("cloudkit.rs.template"),
    offline: include_str!("cloudkit_offline.rs.template"),
    native: include_str!("cloudkit_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("cloudkit_worker.rs.template"),
        javascript: "",
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("http.rs.template");
    include!("sdkrest.rs.template");
    include!("cloudkit.rs.template");
    include!("cloudkit_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {
        Err("the network is off in tests".into())
    }

    #[test]
    fn every_call_stays_offline_and_rejects_bad_input() {
        let none = BlastoCloudkitOptions::default;
        assert_eq!(
            blasto_cloudkit_query_records("abc123".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_cloudkit_query_records("bad id".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert!(
            blasto_cloudkit_query_records("abc123".into(), "not-json".into(), none())
                .unwrap_err()
                .contains("JSON")
        );
        assert_eq!(
            blasto_cloudkit_lookup_records("abc123".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_cloudkit_lookup_records("bad id".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert!(
            blasto_cloudkit_lookup_records("abc123".into(), "not-json".into(), none())
                .unwrap_err()
                .contains("JSON")
        );
        assert_eq!(
            blasto_cloudkit_modify_records("abc123".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_cloudkit_modify_records("bad id".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert!(
            blasto_cloudkit_modify_records("abc123".into(), "not-json".into(), none())
                .unwrap_err()
                .contains("JSON")
        );
        let _ = none;
    }
}
