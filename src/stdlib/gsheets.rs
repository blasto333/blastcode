//! `blasto:gsheets`: Read and write the prices on a café spreadsheet.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "gsheets",
    uses_http: false,
    functions: &[
        Function {
            name: "getSpreadsheet",
            rust: "blasto_gsheets_get_spreadsheet",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "getValues",
            rust: "blasto_gsheets_get_values",
            inputs: &[Input::Text("id"), Input::Text("range")],
        },
        Function {
            name: "updateValues",
            rust: "blasto_gsheets_update_values",
            inputs: &[Input::Text("id"), Input::Text("range"), Input::Text("json")],
        },
        Function {
            name: "createSpreadsheet",
            rust: "blasto_gsheets_create_spreadsheet",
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
    ],
    options_type: "BlastoGsheetsOptions",
    renamed: &[],
    runtime: include_str!("gsheets.rs.template"),
    offline: include_str!("gsheets_offline.rs.template"),
    native: include_str!("gsheets_native.rs.template"),
    crates: include_str!("gsheets.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("gsheets_worker.rs.template"),
        javascript: include_str!("gsheets_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("gsheets.rs.template");
    include!("gsheets_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_gsheets_get_spreadsheet("abc123".into(), Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "gsheets");
        assert_eq!(data["token"], "GOOGLE_SHEETS_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_gsheets_get_spreadsheet("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
