//! `blasto:apns`: Apple Push Notification service through the portable HTTP client.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "apns",
    uses_http: true,
    functions: &[Function {
        name: "send",
        rust: "blasto_apns_send",
        inputs: &[Input::Text("id"), Input::Text("json")],
    }],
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
        OptionField {
            name: "topicEnv",
            rust: "topic_env",
            kind: OptionKind::Env,
        },
    ],
    options_type: "BlastoApnsOptions",
    renamed: &[],
    runtime: include_str!("apns.rs.template"),
    offline: include_str!("apns_offline.rs.template"),
    native: include_str!("apns_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("apns_worker.rs.template"),
        javascript: "",
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("http.rs.template");
    include!("sdkrest.rs.template");
    include!("apns.rs.template");
    include!("apns_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {
        Err("the network is off in tests".into())
    }

    #[test]
    fn every_call_stays_offline_and_rejects_bad_input() {
        let none = BlastoApnsOptions::default;
        assert_eq!(
            blasto_apns_send("abc123".into(), r#"{"ok":true}"#.into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_apns_send("bad id".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert!(blasto_apns_send("abc123".into(), "not-json".into(), none())
            .unwrap_err()
            .contains("JSON"));
        let _ = none;
    }
}
