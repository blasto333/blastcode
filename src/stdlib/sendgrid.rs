//! `blasto:sendgrid`: REST calls to SendGrid through the shared HTTP transport.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "sendgrid",
    uses_http: false,
    functions: &[Function {
        name: "sendEmail",
        rust: "blasto_sendgrid_send_email",
        inputs: &[Input::Text("mailJson")],
    }],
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
    options_type: "BlastoSendgridOptions",
    renamed: &[("send", "sendEmail"), ("mailSend", "sendEmail")],
    runtime: include_str!("sendgrid.rs.template"),
    offline: include_str!("sendgrid_offline.rs.template"),
    native: include_str!("sendgrid_native.rs.template"),
    crates: include_str!("sendgrid.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("sendgrid_worker.rs.template"),
        javascript: include_str!("sendgrid_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;
    include!("rest.rs.template");
    include!("sendgrid.rs.template");
    include!("sendgrid_worker.rs.template");
    include!("rest_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_worker_gets_names_of_variables_and_a_checked_path() {
        let none = BlastoSendgridOptions::default;
        let data = message(blasto_sendgrid_send_email(
            "{\"personalizations\":[]}".into(),
            none(),
        ));
        assert_eq!(data["module"], "sendgrid");
        assert_eq!(data["action"], "sendEmail");
        assert_eq!(data["method"], "POST");
        assert_eq!(data["tokenEnv"], "SENDGRID_API_KEY");
        assert_eq!(data["baseEnv"], "SENDGRID_API_BASE");
        assert_eq!(data["retries"], 2);
        let options = BlastoSendgridOptions {
            token_env: Some("CAFE_TOKEN"),
            base_url_env: Some("CAFE_BASE"),
            max_retries: Some(0),
        };
        let data = message(blasto_sendgrid_send_email(
            "{\"personalizations\":[]}".into(),
            options,
        ));
        assert_eq!(data["tokenEnv"], "CAFE_TOKEN");
        assert_eq!(data["baseEnv"], "CAFE_BASE");
        assert_eq!(data["retries"], 0);
    }

    #[test]
    fn bad_input_and_retries_give_a_reason() {
        let none = BlastoSendgridOptions::default;
        let err = blasto_sendgrid_send_email("not-json".into(), none()).unwrap_err();
        assert!(err.contains("JSON"), "{err}");
        let options = BlastoSendgridOptions {
            max_retries: Some(11),
            ..none()
        };
        let err =
            blasto_sendgrid_send_email("{\"personalizations\":[]}".into(), options).unwrap_err();
        assert!(err.contains("maxRetries"), "{err}");
    }
}
