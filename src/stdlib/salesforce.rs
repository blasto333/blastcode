//! `blasto:salesforce`: REST calls to Salesforce through the shared HTTP transport.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "salesforce",
    uses_http: false,
    functions: &[
        Function {
            name: "query",
            rust: "blasto_salesforce_query",
            inputs: &[Input::Text("soql")],
        },
        Function {
            name: "getRecord",
            rust: "blasto_salesforce_get_record",
            inputs: &[Input::Text("sobject"), Input::Text("id")],
        },
        Function {
            name: "createRecord",
            rust: "blasto_salesforce_create_record",
            inputs: &[Input::Text("sobject"), Input::Text("bodyJson")],
        },
        Function {
            name: "updateRecord",
            rust: "blasto_salesforce_update_record",
            inputs: &[
                Input::Text("sobject"),
                Input::Text("id"),
                Input::Text("bodyJson"),
            ],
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
    options_type: "BlastoSalesforceOptions",
    renamed: &[("soql", "query")],
    runtime: include_str!("salesforce.rs.template"),
    offline: include_str!("salesforce_offline.rs.template"),
    native: include_str!("salesforce_native.rs.template"),
    crates: include_str!("salesforce.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("salesforce_worker.rs.template"),
        javascript: include_str!("salesforce_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;
    include!("rest.rs.template");
    include!("salesforce.rs.template");
    include!("salesforce_worker.rs.template");
    include!("rest_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_worker_gets_names_of_variables_and_a_checked_path() {
        let none = BlastoSalesforceOptions::default;
        let data = message(blasto_salesforce_query(
            "SELECT Id FROM Account".into(),
            none(),
        ));
        assert_eq!(data["module"], "salesforce");
        assert_eq!(data["action"], "query");
        assert_eq!(data["method"], "GET");
        assert_eq!(data["tokenEnv"], "SALESFORCE_ACCESS_TOKEN");
        assert_eq!(data["baseEnv"], "SALESFORCE_INSTANCE_URL");
        assert_eq!(data["retries"], 2);
        let options = BlastoSalesforceOptions {
            token_env: Some("CAFE_TOKEN"),
            base_url_env: Some("CAFE_BASE"),
            max_retries: Some(0),
        };
        let data = message(blasto_salesforce_query(
            "SELECT Id FROM Account".into(),
            options,
        ));
        assert_eq!(data["tokenEnv"], "CAFE_TOKEN");
        assert_eq!(data["baseEnv"], "CAFE_BASE");
        assert_eq!(data["retries"], 0);
    }

    #[test]
    fn bad_input_and_retries_give_a_reason() {
        let none = BlastoSalesforceOptions::default;
        let err =
            blasto_salesforce_get_record("Account".into(), "../x".into(), none()).unwrap_err();
        assert!(err.contains("id"), "{err}");
        let options = BlastoSalesforceOptions {
            max_retries: Some(11),
            ..none()
        };
        let err = blasto_salesforce_query("SELECT Id FROM Account".into(), options).unwrap_err();
        assert!(err.contains("maxRetries"), "{err}");
    }
}
