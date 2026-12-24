//! `blasto:twilio`: REST calls to Twilio through the shared HTTP transport.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "twilio",
    uses_http: false,
    functions: &[
        Function {
            name: "sendSms",
            rust: "blasto_twilio_send_sms",
            inputs: &[Input::Text("to"), Input::Text("from"), Input::Text("body")],
        },
        Function {
            name: "getMessage",
            rust: "blasto_twilio_get_message",
            inputs: &[Input::Text("sid")],
        },
        Function {
            name: "listMessages",
            rust: "blasto_twilio_list_messages",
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
            name: "accountEnv",
            rust: "account_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "maxRetries",
            rust: "max_retries",
            kind: OptionKind::Count,
        },
    ],
    options_type: "BlastoTwilioOptions",
    renamed: &[("send", "sendSms"), ("createMessage", "sendSms")],
    runtime: include_str!("twilio.rs.template"),
    offline: include_str!("twilio_offline.rs.template"),
    native: include_str!("twilio_native.rs.template"),
    crates: include_str!("twilio.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("twilio_worker.rs.template"),
        javascript: include_str!("twilio_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;
    include!("rest.rs.template");
    include!("twilio.rs.template");
    include!("twilio_worker.rs.template");
    include!("rest_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_worker_gets_names_of_variables_and_a_checked_path() {
        let none = BlastoTwilioOptions::default;
        let data = message(blasto_twilio_send_sms(
            "+15551212".into(),
            "+15550000".into(),
            "Tea".into(),
            none(),
        ));
        assert_eq!(data["module"], "twilio");
        assert_eq!(data["action"], "sendSms");
        assert_eq!(data["method"], "POST");
        assert_eq!(data["tokenEnv"], "TWILIO_AUTH_TOKEN");
        assert_eq!(data["baseEnv"], "TWILIO_API_BASE");
        assert_eq!(data["retries"], 2);
        let options = BlastoTwilioOptions {
            token_env: Some("CAFE_TOKEN"),
            base_url_env: Some("CAFE_BASE"),
            account_env: Some("CAFE_ACCOUNT"),
            max_retries: Some(0),
        };
        let data = message(blasto_twilio_send_sms(
            "+15551212".into(),
            "+15550000".into(),
            "Tea".into(),
            options,
        ));
        assert_eq!(data["tokenEnv"], "CAFE_TOKEN");
        assert_eq!(data["baseEnv"], "CAFE_BASE");
        assert_eq!(data["retries"], 0);
    }

    #[test]
    fn bad_input_and_retries_give_a_reason() {
        let none = BlastoTwilioOptions::default;
        let err = blasto_twilio_get_message("../x".into(), none()).unwrap_err();
        assert!(err.contains("id"), "{err}");
        let options = BlastoTwilioOptions {
            max_retries: Some(11),
            ..none()
        };
        let err = blasto_twilio_send_sms(
            "+15551212".into(),
            "+15550000".into(),
            "Tea".into(),
            options,
        )
        .unwrap_err();
        assert!(err.contains("maxRetries"), "{err}");
    }
}
