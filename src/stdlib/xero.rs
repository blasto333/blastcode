//! `blasto:xero`: Xero through the portable HTTP client.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "xero",
    uses_http: true,
    functions: &[
        Function {
            name: "getOrganisation",
            rust: "blasto_xero_get_organisation",
            inputs: &[],
        },
        Function {
            name: "getInvoices",
            rust: "blasto_xero_get_invoices",
            inputs: &[],
        },
        Function {
            name: "createInvoice",
            rust: "blasto_xero_create_invoice",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "getContacts",
            rust: "blasto_xero_get_contacts",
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
        OptionField {
            name: "tenantEnv",
            rust: "tenant_env",
            kind: OptionKind::Env,
        },
    ],
    options_type: "BlastoXeroOptions",
    renamed: &[],
    runtime: include_str!("xero.rs.template"),
    offline: include_str!("xero_offline.rs.template"),
    native: include_str!("xero_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("xero_worker.rs.template"),
        javascript: "",
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("http.rs.template");
    include!("sdkrest.rs.template");
    include!("xero.rs.template");
    include!("xero_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {
        Err("the network is off in tests".into())
    }

    #[test]
    fn every_call_stays_offline_and_rejects_bad_input() {
        let none = BlastoXeroOptions::default;
        assert_eq!(
            blasto_xero_get_organisation(none()).unwrap_err(),
            "the network is off in tests"
        );
        assert_eq!(
            blasto_xero_get_invoices(none()).unwrap_err(),
            "the network is off in tests"
        );
        assert_eq!(
            blasto_xero_create_invoice(r#"{"ok":true}"#.into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_xero_create_invoice("not-json".into(), none())
            .unwrap_err()
            .contains("JSON"));
        assert_eq!(
            blasto_xero_get_contacts(none()).unwrap_err(),
            "the network is off in tests"
        );
        let _ = none;
    }
}
