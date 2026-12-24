//! `blasto:coinbase`: Coinbase through the portable HTTP client.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "coinbase",
    uses_http: true,
    functions: &[
        Function {
            name: "getAccounts",
            rust: "blasto_coinbase_get_accounts",
            inputs: &[],
        },
        Function {
            name: "getAccount",
            rust: "blasto_coinbase_get_account",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "sendMoney",
            rust: "blasto_coinbase_send_money",
            inputs: &[Input::Text("id"), Input::Text("json")],
        },
        Function {
            name: "getExchangeRates",
            rust: "blasto_coinbase_get_exchange_rates",
            inputs: &[],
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
    options_type: "BlastoCoinbaseOptions",
    renamed: &[],
    runtime: include_str!("coinbase.rs.template"),
    offline: include_str!("coinbase_offline.rs.template"),
    native: include_str!("coinbase_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("coinbase_worker.rs.template"),
        javascript: "",
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("http.rs.template");
    include!("sdkrest.rs.template");
    include!("coinbase.rs.template");
    include!("coinbase_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {
        Err("the network is off in tests".into())
    }

    #[test]
    fn every_call_stays_offline_and_rejects_bad_input() {
        let none = BlastoCoinbaseOptions::default;
        assert_eq!(
            blasto_coinbase_get_accounts(none()).unwrap_err(),
            "the network is off in tests"
        );
        assert_eq!(
            blasto_coinbase_get_account("abc123".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_coinbase_get_account("bad id".into(), none())
            .unwrap_err()
            .contains("use an id"));
        assert_eq!(
            blasto_coinbase_send_money("abc123".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_coinbase_send_money("bad id".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert!(
            blasto_coinbase_send_money("abc123".into(), "not-json".into(), none())
                .unwrap_err()
                .contains("JSON")
        );
        assert_eq!(
            blasto_coinbase_get_exchange_rates(none()).unwrap_err(),
            "the network is off in tests"
        );
        let _ = none;
    }
}
