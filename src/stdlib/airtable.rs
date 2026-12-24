//! `blasto:airtable`: List and update rows in a café base.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "airtable",
    uses_http: false,
    functions: &[
        Function {
            name: "listRecords",
            rust: "blasto_airtable_list_records",
            inputs: &[Input::Text("base"), Input::Text("table")],
        },
        Function {
            name: "getRecord",
            rust: "blasto_airtable_get_record",
            inputs: &[Input::Text("base"), Input::Text("table"), Input::Text("id")],
        },
        Function {
            name: "createRecord",
            rust: "blasto_airtable_create_record",
            inputs: &[
                Input::Text("base"),
                Input::Text("table"),
                Input::Text("json"),
            ],
        },
        Function {
            name: "updateRecord",
            rust: "blasto_airtable_update_record",
            inputs: &[
                Input::Text("base"),
                Input::Text("table"),
                Input::Text("id"),
                Input::Text("json"),
            ],
        },
        Function {
            name: "deleteRecord",
            rust: "blasto_airtable_delete_record",
            inputs: &[Input::Text("base"), Input::Text("table"), Input::Text("id")],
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
    options_type: "BlastoAirtableOptions",
    renamed: &[],
    runtime: include_str!("airtable.rs.template"),
    offline: include_str!("airtable_offline.rs.template"),
    native: include_str!("airtable_native.rs.template"),
    crates: include_str!("airtable.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("airtable_worker.rs.template"),
        javascript: include_str!("airtable_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("airtable.rs.template");
    include!("airtable_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result =
            blasto_airtable_list_records("abc123".into(), "today".into(), Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "airtable");
        assert_eq!(data["token"], "AIRTABLE_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_airtable_list_records("a/b".into(), "x".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
