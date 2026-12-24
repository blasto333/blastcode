//! `blasto:amazon`: List marketplace orders and catalog items.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "amazon",
    uses_http: false,
    functions: &[
        Function {
            name: "listOrders",
            rust: "blasto_amazon_list_orders",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "getOrder",
            rust: "blasto_amazon_get_order",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "listCatalog",
            rust: "blasto_amazon_list_catalog",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "getCatalogItem",
            rust: "blasto_amazon_get_catalog_item",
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
            name: "urlEnv",
            rust: "url_env",
            kind: OptionKind::Env,
        },
    ],
    options_type: "BlastoAmazonOptions",
    renamed: &[],
    runtime: include_str!("amazon.rs.template"),
    offline: include_str!("amazon_offline.rs.template"),
    native: include_str!("amazon_native.rs.template"),
    crates: include_str!("amazon.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("amazon_worker.rs.template"),
        javascript: include_str!("amazon_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("amazon.rs.template");
    include!("amazon_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_amazon_list_orders("tea".into(), Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "amazon");
        assert_eq!(data["token"], "AMAZON_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_amazon_get_order("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
