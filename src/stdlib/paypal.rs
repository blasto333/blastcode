//! `blasto:paypal`: Create an order and read its status.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "paypal",
    uses_http: false,
    functions: &[
        Function {
            name: "createOrder",
            rust: "blasto_paypal_create_order",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "getOrder",
            rust: "blasto_paypal_get_order",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "captureOrder",
            rust: "blasto_paypal_capture_order",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "listOrders",
            rust: "blasto_paypal_list_orders",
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
    options_type: "BlastoPaypalOptions",
    renamed: &[],
    runtime: include_str!("paypal.rs.template"),
    offline: include_str!("paypal_offline.rs.template"),
    native: include_str!("paypal_native.rs.template"),
    crates: include_str!("paypal.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("paypal_worker.rs.template"),
        javascript: include_str!("paypal_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("paypal.rs.template");
    include!("paypal_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_paypal_create_order(
            "{\"to\":\"a@b.c\",\"subject\":\"Hi\",\"body\":\"Tea\"}".into(),
            Default::default(),
        );
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "paypal");
        assert_eq!(data["token"], "PAYPAL_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_paypal_get_order("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
