//! `blasto:stripe`: REST calls to Stripe through the shared HTTP transport.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "stripe",
    uses_http: false,
    functions: &[
        Function {
            name: "createCustomer",
            rust: "blasto_stripe_create_customer",
            inputs: &[Input::Text("fieldsJson")],
        },
        Function {
            name: "getCustomer",
            rust: "blasto_stripe_get_customer",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "createPaymentIntent",
            rust: "blasto_stripe_create_payment_intent",
            inputs: &[Input::Text("fieldsJson")],
        },
        Function {
            name: "getPaymentIntent",
            rust: "blasto_stripe_get_payment_intent",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "createRefund",
            rust: "blasto_stripe_create_refund",
            inputs: &[Input::Text("fieldsJson")],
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
    options_type: "BlastoStripeOptions",
    renamed: &[
        ("createCharge", "createPaymentIntent"),
        ("refund", "createRefund"),
    ],
    runtime: include_str!("stripe.rs.template"),
    offline: include_str!("stripe_offline.rs.template"),
    native: include_str!("stripe_native.rs.template"),
    crates: include_str!("stripe.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("stripe_worker.rs.template"),
        javascript: include_str!("stripe_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;
    include!("rest.rs.template");
    include!("stripe.rs.template");
    include!("stripe_worker.rs.template");
    include!("rest_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_worker_gets_names_of_variables_and_a_checked_path() {
        let none = BlastoStripeOptions::default;
        let data = message(blasto_stripe_create_customer(
            "{\"name\":\"Tea\"}".into(),
            none(),
        ));
        assert_eq!(data["module"], "stripe");
        assert_eq!(data["action"], "createCustomer");
        assert_eq!(data["method"], "POST");
        assert_eq!(data["tokenEnv"], "STRIPE_SECRET_KEY");
        assert_eq!(data["baseEnv"], "STRIPE_API_BASE");
        assert_eq!(data["retries"], 2);
        let options = BlastoStripeOptions {
            token_env: Some("CAFE_TOKEN"),
            base_url_env: Some("CAFE_BASE"),
            max_retries: Some(0),
        };
        let data = message(blasto_stripe_create_customer(
            "{\"name\":\"Tea\"}".into(),
            options,
        ));
        assert_eq!(data["tokenEnv"], "CAFE_TOKEN");
        assert_eq!(data["baseEnv"], "CAFE_BASE");
        assert_eq!(data["retries"], 0);
    }

    #[test]
    fn bad_input_and_retries_give_a_reason() {
        let none = BlastoStripeOptions::default;
        let err = blasto_stripe_get_customer("../x".into(), none()).unwrap_err();
        assert!(err.contains("id"), "{err}");
        let options = BlastoStripeOptions {
            max_retries: Some(11),
            ..none()
        };
        let err = blasto_stripe_create_customer("{\"name\":\"Tea\"}".into(), options).unwrap_err();
        assert!(err.contains("maxRetries"), "{err}");
    }
}
