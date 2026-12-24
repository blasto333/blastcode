//! `blasto:docusign`: Create an envelope and check whether it is signed.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "docusign",
    uses_http: false,
    functions: &[
        Function {
            name: "listEnvelopes",
            rust: "blasto_docusign_list_envelopes",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "getEnvelope",
            rust: "blasto_docusign_get_envelope",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "createEnvelope",
            rust: "blasto_docusign_create_envelope",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "updateEnvelope",
            rust: "blasto_docusign_update_envelope",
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
    options_type: "BlastoDocusignOptions",
    renamed: &[],
    runtime: include_str!("docusign.rs.template"),
    offline: include_str!("docusign_offline.rs.template"),
    native: include_str!("docusign_native.rs.template"),
    crates: include_str!("docusign.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("docusign_worker.rs.template"),
        javascript: include_str!("docusign_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("docusign.rs.template");
    include!("docusign_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_docusign_list_envelopes("tea".into(), Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "docusign");
        assert_eq!(data["token"], "DOCUSIGN_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_docusign_get_envelope("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
