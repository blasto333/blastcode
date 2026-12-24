//! `blasto:shippo`: Shippo through the portable HTTP client.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "shippo",
    uses_http: true,
    functions: &[
        Function {
            name: "createShipment",
            rust: "blasto_shippo_create_shipment",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "getRates",
            rust: "blasto_shippo_get_rates",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "createTransaction",
            rust: "blasto_shippo_create_transaction",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "getTracking",
            rust: "blasto_shippo_get_tracking",
            inputs: &[Input::Text("id"), Input::Text("id2")],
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
    options_type: "BlastoShippoOptions",
    renamed: &[],
    runtime: include_str!("shippo.rs.template"),
    offline: include_str!("shippo_offline.rs.template"),
    native: include_str!("shippo_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("shippo_worker.rs.template"),
        javascript: "",
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("http.rs.template");
    include!("sdkrest.rs.template");
    include!("shippo.rs.template");
    include!("shippo_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {
        Err("the network is off in tests".into())
    }

    #[test]
    fn every_call_stays_offline_and_rejects_bad_input() {
        let none = BlastoShippoOptions::default;
        assert_eq!(
            blasto_shippo_create_shipment(r#"{"ok":true}"#.into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_shippo_create_shipment("not-json".into(), none())
            .unwrap_err()
            .contains("JSON"));
        assert_eq!(
            blasto_shippo_get_rates("abc123".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_shippo_get_rates("bad id".into(), none())
            .unwrap_err()
            .contains("use an id"));
        assert_eq!(
            blasto_shippo_create_transaction(r#"{"ok":true}"#.into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_shippo_create_transaction("not-json".into(), none())
            .unwrap_err()
            .contains("JSON"));
        assert_eq!(
            blasto_shippo_get_tracking("abc123".into(), "abc123".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_shippo_get_tracking("bad id".into(), "abc123".into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert!(
            blasto_shippo_get_tracking("abc123".into(), "bad id".into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        let _ = none;
    }
}
