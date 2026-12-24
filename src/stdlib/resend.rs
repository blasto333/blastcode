//! `blasto:resend`: REST calls to Resend through the shared HTTP transport.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "resend",
    uses_http: false,
    functions: &[
        Function {
            name: "sendEmail",
            rust: "blasto_resend_send_email",
            inputs: &[Input::Text("mailJson")],
        },
        Function {
            name: "getEmail",
            rust: "blasto_resend_get_email",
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
    options_type: "BlastoResendOptions",
    renamed: &[("send", "sendEmail")],
    runtime: include_str!("resend.rs.template"),
    offline: include_str!("resend_offline.rs.template"),
    native: include_str!("resend_native.rs.template"),
    crates: include_str!("resend.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("resend_worker.rs.template"),
        javascript: include_str!("resend_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;
    include!("rest.rs.template");
    include!("resend.rs.template");
    include!("resend_worker.rs.template");
    include!("rest_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_worker_gets_names_of_variables_and_a_checked_path() {
        let none = BlastoResendOptions::default;
        let data = message(blasto_resend_send_email(
            "{\"from\":\"a@b.c\"}".into(),
            none(),
        ));
        assert_eq!(data["module"], "resend");
        assert_eq!(data["action"], "sendEmail");
        assert_eq!(data["method"], "POST");
        assert_eq!(data["tokenEnv"], "RESEND_API_KEY");
        assert_eq!(data["baseEnv"], "RESEND_API_BASE");
        assert_eq!(data["retries"], 2);
        let options = BlastoResendOptions {
            token_env: Some("CAFE_TOKEN"),
            base_url_env: Some("CAFE_BASE"),
            max_retries: Some(0),
        };
        let data = message(blasto_resend_send_email(
            "{\"from\":\"a@b.c\"}".into(),
            options,
        ));
        assert_eq!(data["tokenEnv"], "CAFE_TOKEN");
        assert_eq!(data["baseEnv"], "CAFE_BASE");
        assert_eq!(data["retries"], 0);
    }

    #[test]
    fn bad_input_and_retries_give_a_reason() {
        let none = BlastoResendOptions::default;
        let err = blasto_resend_get_email("../x".into(), none()).unwrap_err();
        assert!(err.contains("id"), "{err}");
        let options = BlastoResendOptions {
            max_retries: Some(11),
            ..none()
        };
        let err = blasto_resend_send_email("{\"from\":\"a@b.c\"}".into(), options).unwrap_err();
        assert!(err.contains("maxRetries"), "{err}");
    }
}
