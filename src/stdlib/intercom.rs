//! `blasto:intercom`: Intercom through the portable HTTP client.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "intercom",
    uses_http: true,
    functions: &[
        Function {
            name: "getContact",
            rust: "blasto_intercom_get_contact",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "createContact",
            rust: "blasto_intercom_create_contact",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "listConversations",
            rust: "blasto_intercom_list_conversations",
            inputs: &[],
        },
        Function {
            name: "reply",
            rust: "blasto_intercom_reply",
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
    options_type: "BlastoIntercomOptions",
    renamed: &[],
    runtime: include_str!("intercom.rs.template"),
    offline: include_str!("intercom_offline.rs.template"),
    native: include_str!("intercom_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("intercom_worker.rs.template"),
        javascript: "",
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("http.rs.template");
    include!("sdkrest.rs.template");
    include!("intercom.rs.template");
    include!("intercom_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {
        Err("the network is off in tests".into())
    }

    #[test]
    fn every_call_stays_offline_and_rejects_bad_input() {
        let none = BlastoIntercomOptions::default;
        assert_eq!(
            blasto_intercom_get_contact("abc123".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_intercom_get_contact("bad id".into(), none())
            .unwrap_err()
            .contains("use an id"));
        assert_eq!(
            blasto_intercom_create_contact(r#"{"ok":true}"#.into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_intercom_create_contact("not-json".into(), none())
            .unwrap_err()
            .contains("JSON"));
        assert_eq!(
            blasto_intercom_list_conversations(none()).unwrap_err(),
            "the network is off in tests"
        );
        assert_eq!(
            blasto_intercom_reply("abc123".into(), r#"{"ok":true}"#.into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_intercom_reply("bad id".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert!(
            blasto_intercom_reply("abc123".into(), "not-json".into(), none())
                .unwrap_err()
                .contains("JSON")
        );
        let _ = none;
    }
}
