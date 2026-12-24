//! `blasto:plaid`: Plaid through the portable HTTP client.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "plaid",
    uses_http: true,
    functions: &[
        Function {
            name: "createLinkToken",
            rust: "blasto_plaid_create_link_token",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "exchangePublicToken",
            rust: "blasto_plaid_exchange_public_token",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "getAccounts",
            rust: "blasto_plaid_get_accounts",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "getTransactions",
            rust: "blasto_plaid_get_transactions",
            inputs: &[Input::Text("json")],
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
        OptionField {
            name: "clientIdEnv",
            rust: "client_id_env",
            kind: OptionKind::Env,
        },
    ],
    options_type: "BlastoPlaidOptions",
    renamed: &[],
    runtime: include_str!("plaid.rs.template"),
    offline: include_str!("plaid_offline.rs.template"),
    native: include_str!("plaid_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("plaid_worker.rs.template"),
        javascript: "",
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("http.rs.template");
    include!("sdkrest.rs.template");
    include!("plaid.rs.template");
    include!("plaid_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {
        Err("the network is off in tests".into())
    }

    #[test]
    fn every_call_stays_offline_and_rejects_bad_input() {
        let none = BlastoPlaidOptions::default;
        assert_eq!(
            blasto_plaid_create_link_token(r#"{"ok":true}"#.into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_plaid_create_link_token("not-json".into(), none())
            .unwrap_err()
            .contains("JSON"));
        assert_eq!(
            blasto_plaid_exchange_public_token(r#"{"ok":true}"#.into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_plaid_exchange_public_token("not-json".into(), none())
                .unwrap_err()
                .contains("JSON")
        );
        assert_eq!(
            blasto_plaid_get_accounts(r#"{"ok":true}"#.into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_plaid_get_accounts("not-json".into(), none())
            .unwrap_err()
            .contains("JSON"));
        assert_eq!(
            blasto_plaid_get_transactions(r#"{"ok":true}"#.into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_plaid_get_transactions("not-json".into(), none())
            .unwrap_err()
            .contains("JSON"));
        let _ = none;
    }
}
