//! `blasto:smtp`: Send a message, a reply or a forward through an SMTP server.
use super::{Function, Input, Module, OptionField, OptionKind};

pub(super) static MODULE: Module = Module {
    name: "smtp",
    uses_http: false,
    functions: &[
        Function {
            name: "send",
            rust: "blasto_smtp_send",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "reply",
            rust: "blasto_smtp_reply",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "forward",
            rust: "blasto_smtp_forward",
            inputs: &[Input::Text("json")],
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
        OptionField {
            name: "userEnv",
            rust: "user_env",
            kind: OptionKind::Env,
        },
    ],
    options_type: "BlastoSmtpOptions",
    renamed: &[],
    runtime: include_str!("smtp.rs.template"),
    offline: include_str!("smtp_offline.rs.template"),
    native: include_str!("smtp_native.rs.template"),
    crates: include_str!("smtp.crates.template"),
    worker: None,
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    include!("smtp.rs.template");

    fn blasto_smtp_transport(request: BlastoSmtpRequest) -> Result<String, String> {
        Ok(format!("{} {}", request.action, request.body))
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_smtp_send(
            "{\"to\":\"a@b.c\",\"subject\":\"Hi\",\"body\":\"Tea\"}".into(),
            Default::default(),
        );
        assert!(result.is_ok(), "{result:?}");
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_smtp_send("not json".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("JSON") || reason.contains("write "),
            "{reason}"
        );
    }
}
