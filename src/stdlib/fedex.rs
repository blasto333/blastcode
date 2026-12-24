//! `blasto:fedex`: FedEx through the portable HTTP client.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "fedex",
    uses_http: true,
    functions: &[
        Function {
            name: "track",
            rust: "blasto_fedex_track",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "rate",
            rust: "blasto_fedex_rate",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "ship",
            rust: "blasto_fedex_ship",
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
    ],
    options_type: "BlastoFedexOptions",
    renamed: &[],
    runtime: include_str!("fedex.rs.template"),
    offline: include_str!("fedex_offline.rs.template"),
    native: include_str!("fedex_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("fedex_worker.rs.template"),
        javascript: "",
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("http.rs.template");
    include!("sdkrest.rs.template");
    include!("fedex.rs.template");
    include!("fedex_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {
        Err("the network is off in tests".into())
    }

    #[test]
    fn every_call_stays_offline_and_rejects_bad_input() {
        let none = BlastoFedexOptions::default;
        assert_eq!(
            blasto_fedex_track(r#"{"ok":true}"#.into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_fedex_track("not-json".into(), none())
            .unwrap_err()
            .contains("JSON"));
        assert_eq!(
            blasto_fedex_rate(r#"{"ok":true}"#.into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_fedex_rate("not-json".into(), none())
            .unwrap_err()
            .contains("JSON"));
        assert_eq!(
            blasto_fedex_ship(r#"{"ok":true}"#.into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_fedex_ship("not-json".into(), none())
            .unwrap_err()
            .contains("JSON"));
        let _ = none;
    }
}
