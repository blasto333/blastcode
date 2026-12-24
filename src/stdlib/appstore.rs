//! `blasto:appstore`: App Store Server API through the portable HTTP client.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "appstore",
    uses_http: true,
    functions: &[
        Function {
            name: "getTransaction",
            rust: "blasto_appstore_get_transaction",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "getTransactionHistory",
            rust: "blasto_appstore_get_transaction_history",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "getSubscriptionStatuses",
            rust: "blasto_appstore_get_subscription_statuses",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "lookupOrder",
            rust: "blasto_appstore_lookup_order",
            inputs: &[Input::Text("id")],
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
    options_type: "BlastoAppstoreOptions",
    renamed: &[],
    runtime: include_str!("appstore.rs.template"),
    offline: include_str!("appstore_offline.rs.template"),
    native: include_str!("appstore_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("appstore_worker.rs.template"),
        javascript: "",
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("http.rs.template");
    include!("sdkrest.rs.template");
    include!("appstore.rs.template");
    include!("appstore_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {
        Err("the network is off in tests".into())
    }

    #[test]
    fn every_call_stays_offline_and_rejects_bad_input() {
        let none = BlastoAppstoreOptions::default;
        assert_eq!(
            blasto_appstore_get_transaction("abc123".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_appstore_get_transaction("bad id".into(), none())
            .unwrap_err()
            .contains("use an id"));
        assert_eq!(
            blasto_appstore_get_transaction_history("abc123".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_appstore_get_transaction_history("bad id".into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert_eq!(
            blasto_appstore_get_subscription_statuses("abc123".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_appstore_get_subscription_statuses("bad id".into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert_eq!(
            blasto_appstore_lookup_order("abc123".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_appstore_lookup_order("bad id".into(), none())
            .unwrap_err()
            .contains("use an id"));
        assert_eq!(
            blasto_sdkrest_status(401),
            r#"{"ok":false,"status":401,"code":"unauthorized"}"#
        );
        assert!(blasto_sdkrest_segment("bad/id")
            .unwrap_err()
            .contains("path value"));
        assert!(blasto_sdkrest_resource("../today")
            .unwrap_err()
            .contains("resource name"));
        assert_eq!(
            blasto_sdkrest_query(&[("q", "tea"), ("type", "track")]),
            "?q=tea&type=track"
        );
        let _ = none;
    }
}
