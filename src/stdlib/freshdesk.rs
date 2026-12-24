//! `blasto:freshdesk`: Freshdesk through the portable HTTP client.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "freshdesk",
    uses_http: true,
    functions: &[
        Function {
            name: "getTicket",
            rust: "blasto_freshdesk_get_ticket",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "createTicket",
            rust: "blasto_freshdesk_create_ticket",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "listTickets",
            rust: "blasto_freshdesk_list_tickets",
            inputs: &[],
        },
        Function {
            name: "updateTicket",
            rust: "blasto_freshdesk_update_ticket",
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
    options_type: "BlastoFreshdeskOptions",
    renamed: &[],
    runtime: include_str!("freshdesk.rs.template"),
    offline: include_str!("freshdesk_offline.rs.template"),
    native: include_str!("freshdesk_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("freshdesk_worker.rs.template"),
        javascript: "",
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("http.rs.template");
    include!("sdkrest.rs.template");
    include!("freshdesk.rs.template");
    include!("freshdesk_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {
        Err("the network is off in tests".into())
    }

    #[test]
    fn every_call_stays_offline_and_rejects_bad_input() {
        let none = BlastoFreshdeskOptions::default;
        assert_eq!(
            blasto_freshdesk_get_ticket("abc123".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_freshdesk_get_ticket("bad id".into(), none())
            .unwrap_err()
            .contains("use an id"));
        assert_eq!(
            blasto_freshdesk_create_ticket(r#"{"ok":true}"#.into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_freshdesk_create_ticket("not-json".into(), none())
            .unwrap_err()
            .contains("JSON"));
        assert_eq!(
            blasto_freshdesk_list_tickets(none()).unwrap_err(),
            "the network is off in tests"
        );
        assert_eq!(
            blasto_freshdesk_update_ticket("abc123".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_freshdesk_update_ticket("bad id".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert!(
            blasto_freshdesk_update_ticket("abc123".into(), "not-json".into(), none())
                .unwrap_err()
                .contains("JSON")
        );
        let _ = none;
    }
}
