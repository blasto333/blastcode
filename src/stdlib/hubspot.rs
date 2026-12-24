//! `blasto:hubspot`: REST calls to HubSpot through the shared HTTP transport.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "hubspot",
    uses_http: false,
    functions: &[
        Function {
            name: "getContact",
            rust: "blasto_hubspot_get_contact",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "createContact",
            rust: "blasto_hubspot_create_contact",
            inputs: &[Input::Text("bodyJson")],
        },
        Function {
            name: "updateContact",
            rust: "blasto_hubspot_update_contact",
            inputs: &[Input::Text("id"), Input::Text("bodyJson")],
        },
        Function {
            name: "listContacts",
            rust: "blasto_hubspot_list_contacts",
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
            name: "maxRetries",
            rust: "max_retries",
            kind: OptionKind::Count,
        },
    ],
    options_type: "BlastoHubspotOptions",
    renamed: &[("contact", "getContact")],
    runtime: include_str!("hubspot.rs.template"),
    offline: include_str!("hubspot_offline.rs.template"),
    native: include_str!("hubspot_native.rs.template"),
    crates: include_str!("hubspot.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("hubspot_worker.rs.template"),
        javascript: include_str!("hubspot_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;
    include!("rest.rs.template");
    include!("hubspot.rs.template");
    include!("hubspot_worker.rs.template");
    include!("rest_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_worker_gets_names_of_variables_and_a_checked_path() {
        let none = BlastoHubspotOptions::default;
        let data = message(blasto_hubspot_get_contact("123".into(), none()));
        assert_eq!(data["module"], "hubspot");
        assert_eq!(data["action"], "getContact");
        assert_eq!(data["method"], "GET");
        assert_eq!(data["tokenEnv"], "HUBSPOT_ACCESS_TOKEN");
        assert_eq!(data["baseEnv"], "HUBSPOT_API_BASE");
        assert_eq!(data["retries"], 2);
        let options = BlastoHubspotOptions {
            token_env: Some("CAFE_TOKEN"),
            base_url_env: Some("CAFE_BASE"),
            max_retries: Some(0),
        };
        let data = message(blasto_hubspot_get_contact("123".into(), options));
        assert_eq!(data["tokenEnv"], "CAFE_TOKEN");
        assert_eq!(data["baseEnv"], "CAFE_BASE");
        assert_eq!(data["retries"], 0);
    }

    #[test]
    fn bad_input_and_retries_give_a_reason() {
        let none = BlastoHubspotOptions::default;
        let err = blasto_hubspot_get_contact("../x".into(), none()).unwrap_err();
        assert!(err.contains("id"), "{err}");
        let options = BlastoHubspotOptions {
            max_retries: Some(11),
            ..none()
        };
        let err = blasto_hubspot_get_contact("123".into(), options).unwrap_err();
        assert!(err.contains("maxRetries"), "{err}");
    }
}
