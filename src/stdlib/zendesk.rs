//! `blasto:zendesk`: Zendesk through the portable HTTP client.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "zendesk",
    uses_http: true,
    functions: &[
        Function {
            name: "getTicket",
            rust: "blasto_zendesk_get_ticket",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "createTicket",
            rust: "blasto_zendesk_create_ticket",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "listTickets",
            rust: "blasto_zendesk_list_tickets",
            inputs: &[],
        },
        Function {
            name: "updateTicket",
            rust: "blasto_zendesk_update_ticket",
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
    options_type: "BlastoZendeskOptions",
    renamed: &[],
    runtime: include_str!("zendesk.rs.template"),
    offline: include_str!("zendesk_offline.rs.template"),
    native: include_str!("zendesk_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("zendesk_worker.rs.template"),
        javascript: "",
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("http.rs.template");
    include!("sdkrest.rs.template");
    include!("zendesk.rs.template");
    include!("zendesk_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {
        Err("the network is off in tests".into())
    }

    #[test]
    fn every_call_stays_offline_and_rejects_bad_input() {
        let none = BlastoZendeskOptions::default;
        assert_eq!(
            blasto_zendesk_get_ticket("abc123".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_zendesk_get_ticket("bad id".into(), none())
            .unwrap_err()
            .contains("use an id"));
        assert_eq!(
            blasto_zendesk_create_ticket(r#"{"ok":true}"#.into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_zendesk_create_ticket("not-json".into(), none())
            .unwrap_err()
            .contains("JSON"));
        assert_eq!(
            blasto_zendesk_list_tickets(none()).unwrap_err(),
            "the network is off in tests"
        );
        assert_eq!(
            blasto_zendesk_update_ticket("abc123".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_zendesk_update_ticket("bad id".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert!(
            blasto_zendesk_update_ticket("abc123".into(), "not-json".into(), none())
                .unwrap_err()
                .contains("JSON")
        );
        let _ = none;
    }
}
