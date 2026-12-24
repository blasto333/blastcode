//! `blasto:shopify`: List products and read an order from a Shopify shop.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "shopify",
    uses_http: false,
    functions: &[
        Function {
            name: "listProducts",
            rust: "blasto_shopify_list_products",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "getProduct",
            rust: "blasto_shopify_get_product",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "createProduct",
            rust: "blasto_shopify_create_product",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "updateProduct",
            rust: "blasto_shopify_update_product",
            inputs: &[Input::Text("id"), Input::Text("json")],
        },
        Function {
            name: "deleteProduct",
            rust: "blasto_shopify_delete_product",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "listOrders",
            rust: "blasto_shopify_list_orders",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "getOrder",
            rust: "blasto_shopify_get_order",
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
    options_type: "BlastoShopifyOptions",
    renamed: &[],
    runtime: include_str!("shopify.rs.template"),
    offline: include_str!("shopify_offline.rs.template"),
    native: include_str!("shopify_native.rs.template"),
    crates: include_str!("shopify.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("shopify_worker.rs.template"),
        javascript: include_str!("shopify_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("shopify.rs.template");
    include!("shopify_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_shopify_list_products("tea".into(), Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "shopify");
        assert_eq!(data["token"], "SHOPIFY_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_shopify_get_product("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
