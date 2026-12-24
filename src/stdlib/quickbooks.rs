//! `blasto:quickbooks`: QuickBooks through the portable HTTP client.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "quickbooks",
    uses_http: true,
    functions: &[
        Function {
            name: "getCompany",
            rust: "blasto_quickbooks_get_company",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "getInvoice",
            rust: "blasto_quickbooks_get_invoice",
            inputs: &[Input::Text("companyId"), Input::Text("id")],
        },
        Function {
            name: "createInvoice",
            rust: "blasto_quickbooks_create_invoice",
            inputs: &[Input::Text("id"), Input::Text("json")],
        },
        Function {
            name: "query",
            rust: "blasto_quickbooks_query",
            inputs: &[Input::Text("id"), Input::Text("query")],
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
    options_type: "BlastoQuickbooksOptions",
    renamed: &[],
    runtime: include_str!("quickbooks.rs.template"),
    offline: include_str!("quickbooks_offline.rs.template"),
    native: include_str!("quickbooks_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("quickbooks_worker.rs.template"),
        javascript: "",
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("http.rs.template");
    include!("sdkrest.rs.template");
    include!("quickbooks.rs.template");
    include!("quickbooks_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {
        Err("the network is off in tests".into())
    }

    #[test]
    fn every_call_stays_offline_and_rejects_bad_input() {
        let none = BlastoQuickbooksOptions::default;
        assert_eq!(
            blasto_quickbooks_get_company("abc123".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_quickbooks_get_company("bad id".into(), none())
            .unwrap_err()
            .contains("use an id"));
        assert_eq!(
            blasto_quickbooks_get_invoice("abc123".into(), "abc123".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_quickbooks_get_invoice("bad id".into(), "abc123".into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert!(
            blasto_quickbooks_get_invoice("abc123".into(), "bad id".into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert_eq!(
            blasto_quickbooks_create_invoice("abc123".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_quickbooks_create_invoice("bad id".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert!(
            blasto_quickbooks_create_invoice("abc123".into(), "not-json".into(), none())
                .unwrap_err()
                .contains("JSON")
        );
        assert_eq!(
            blasto_quickbooks_query("abc123".into(), "tea".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_quickbooks_query("bad id".into(), "tea".into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        let _ = none;
    }
}
