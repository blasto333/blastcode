//! `blasto:gslides`: Create a short slide deck for the daily specials.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "gslides",
    uses_http: false,
    functions: &[
        Function {
            name: "getPresentation",
            rust: "blasto_gslides_get_presentation",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "createPresentation",
            rust: "blasto_gslides_create_presentation",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "updatePresentation",
            rust: "blasto_gslides_update_presentation",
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
    options_type: "BlastoGslidesOptions",
    renamed: &[],
    runtime: include_str!("gslides.rs.template"),
    offline: include_str!("gslides_offline.rs.template"),
    native: include_str!("gslides_native.rs.template"),
    crates: include_str!("gslides.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("gslides_worker.rs.template"),
        javascript: include_str!("gslides_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("gslides.rs.template");
    include!("gslides_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_gslides_get_presentation("abc123".into(), Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "gslides");
        assert_eq!(data["token"], "GOOGLE_SLIDES_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_gslides_get_presentation("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
