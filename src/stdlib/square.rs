//! `blasto:square`: List payments and customers from a Square account.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "square",
    uses_http: false,
    functions: &[
        Function {
            name: "listPayments",
            rust: "blasto_square_list_payments",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "getPayment",
            rust: "blasto_square_get_payment",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "listCustomers",
            rust: "blasto_square_list_customers",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "createCustomer",
            rust: "blasto_square_create_customer",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "listCatalog",
            rust: "blasto_square_list_catalog",
            inputs: &[Input::Text("query")],
        },
    ],
    options: &[
        OptionField {
            name: "tokenEnv",
            rust: "token_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "urlEnv",
            rust: "url_env",
            kind: OptionKind::Env,
        },
    ],
    options_type: "BlastoSquareOptions",
    renamed: &[],
    runtime: include_str!("square.rs.template"),
    offline: include_str!("square_offline.rs.template"),
    native: include_str!("square_native.rs.template"),
    crates: include_str!("square.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("square_worker.rs.template"),
        javascript: include_str!("square_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("square.rs.template");
    include!("square_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_square_list_payments("tea".into(), Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "square");
        assert_eq!(data["token"], "SQUARE_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_square_get_payment("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
