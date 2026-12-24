//! `blasto:gcontacts`: Find a customer and save a new contact.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "gcontacts",
    uses_http: false,
    functions: &[
        Function {
            name: "listContacts",
            rust: "blasto_gcontacts_list_contacts",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "getContact",
            rust: "blasto_gcontacts_get_contact",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "createContact",
            rust: "blasto_gcontacts_create_contact",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "updateContact",
            rust: "blasto_gcontacts_update_contact",
            inputs: &[Input::Text("id"), Input::Text("json")],
        },
        Function {
            name: "deleteContact",
            rust: "blasto_gcontacts_delete_contact",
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
    options_type: "BlastoGcontactsOptions",
    renamed: &[],
    runtime: include_str!("gcontacts.rs.template"),
    offline: include_str!("gcontacts_offline.rs.template"),
    native: include_str!("gcontacts_native.rs.template"),
    crates: include_str!("gcontacts.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("gcontacts_worker.rs.template"),
        javascript: include_str!("gcontacts_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("gcontacts.rs.template");
    include!("gcontacts_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_gcontacts_list_contacts("tea".into(), Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "gcontacts");
        assert_eq!(data["token"], "GOOGLE_CONTACTS_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_gcontacts_get_contact("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
