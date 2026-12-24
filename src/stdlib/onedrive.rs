//! `blasto:onedrive`: Save a menu file in OneDrive and read it back.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "onedrive",
    uses_http: false,
    functions: &[
        Function {
            name: "listFiles",
            rust: "blasto_onedrive_list_files",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "download",
            rust: "blasto_onedrive_download",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "upload",
            rust: "blasto_onedrive_upload",
            inputs: &[Input::Text("name"), Input::Text("body")],
        },
        Function {
            name: "deleteFile",
            rust: "blasto_onedrive_delete_file",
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
    options_type: "BlastoOnedriveOptions",
    renamed: &[],
    runtime: include_str!("onedrive.rs.template"),
    offline: include_str!("onedrive_offline.rs.template"),
    native: include_str!("onedrive_native.rs.template"),
    crates: include_str!("onedrive.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("onedrive_worker.rs.template"),
        javascript: include_str!("onedrive_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("onedrive.rs.template");
    include!("onedrive_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_onedrive_list_files("tea".into(), Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "onedrive");
        assert_eq!(data["token"], "ONEDRIVE_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_onedrive_download("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
