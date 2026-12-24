//! `blasto:gdocs`: Create a menu document and read its text back.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "gdocs",
    uses_http: false,
    functions: &[
        Function {
            name: "getDocument",
            rust: "blasto_gdocs_get_document",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "createDocument",
            rust: "blasto_gdocs_create_document",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "updateDocument",
            rust: "blasto_gdocs_update_document",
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
    options_type: "BlastoGdocsOptions",
    renamed: &[],
    runtime: include_str!("gdocs.rs.template"),
    offline: include_str!("gdocs_offline.rs.template"),
    native: include_str!("gdocs_native.rs.template"),
    crates: include_str!("gdocs.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("gdocs_worker.rs.template"),
        javascript: include_str!("gdocs_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("gdocs.rs.template");
    include!("gdocs_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_gdocs_get_document("abc123".into(), Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "gdocs");
        assert_eq!(data["token"], "GOOGLE_DOCS_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_gdocs_get_document("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
