//! `blasto:calendly`: List scheduled events and the people who booked them.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "calendly",
    uses_http: false,
    functions: &[
        Function {
            name: "getUser",
            rust: "blasto_calendly_get_user",
            inputs: &[],
        },
        Function {
            name: "listEvents",
            rust: "blasto_calendly_list_events",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "getEvent",
            rust: "blasto_calendly_get_event",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "listInvitees",
            rust: "blasto_calendly_list_invitees",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "cancelEvent",
            rust: "blasto_calendly_cancel_event",
            inputs: &[Input::Text("id"), Input::Text("json")],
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
    options_type: "BlastoCalendlyOptions",
    renamed: &[],
    runtime: include_str!("calendly.rs.template"),
    offline: include_str!("calendly_offline.rs.template"),
    native: include_str!("calendly_native.rs.template"),
    crates: include_str!("calendly.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("calendly_worker.rs.template"),
        javascript: include_str!("calendly_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("calendly.rs.template");
    include!("calendly_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_calendly_get_user(Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "calendly");
        assert_eq!(data["token"], "CALENDLY_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_calendly_get_event("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
