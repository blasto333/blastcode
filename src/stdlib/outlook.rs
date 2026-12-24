//! `blasto:outlook`: Read the café inbox, save a draft and send a reply from Outlook.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "outlook",
    uses_http: false,
    functions: &[
        Function {
            name: "listMessages",
            rust: "blasto_outlook_list_messages",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "listThreads",
            rust: "blasto_outlook_list_threads",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "getMessage",
            rust: "blasto_outlook_get_message",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "getAttachment",
            rust: "blasto_outlook_get_attachment",
            inputs: &[Input::Text("id"), Input::Text("attachmentId")],
        },
        Function {
            name: "listDrafts",
            rust: "blasto_outlook_list_drafts",
            inputs: &[],
        },
        Function {
            name: "createDraft",
            rust: "blasto_outlook_create_draft",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "updateDraft",
            rust: "blasto_outlook_update_draft",
            inputs: &[Input::Text("id"), Input::Text("json")],
        },
        Function {
            name: "deleteDraft",
            rust: "blasto_outlook_delete_draft",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "send",
            rust: "blasto_outlook_send",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "sendDraft",
            rust: "blasto_outlook_send_draft",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "listLabels",
            rust: "blasto_outlook_list_labels",
            inputs: &[],
        },
        Function {
            name: "createLabel",
            rust: "blasto_outlook_create_label",
            inputs: &[Input::Text("name")],
        },
        Function {
            name: "deleteLabel",
            rust: "blasto_outlook_delete_label",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "addLabel",
            rust: "blasto_outlook_add_label",
            inputs: &[Input::Text("id"), Input::Text("labelId")],
        },
        Function {
            name: "removeLabel",
            rust: "blasto_outlook_remove_label",
            inputs: &[Input::Text("id"), Input::Text("labelId")],
        },
        Function {
            name: "markRead",
            rust: "blasto_outlook_mark_read",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "markUnread",
            rust: "blasto_outlook_mark_unread",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "archive",
            rust: "blasto_outlook_archive",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "trash",
            rust: "blasto_outlook_trash",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "deleteMessage",
            rust: "blasto_outlook_delete_message",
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
    options_type: "BlastoOutlookOptions",
    renamed: &[("list", "listMessages"), ("read", "getMessage")],
    runtime: include_str!("outlook.rs.template"),
    offline: include_str!("outlook_offline.rs.template"),
    native: include_str!("outlook_native.rs.template"),
    crates: include_str!("outlook.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("outlook_worker.rs.template"),
        javascript: include_str!("outlook_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("outlook.rs.template");
    include!("outlook_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_outlook_list_messages("tea".into(), Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "outlook");
        assert_eq!(data["token"], "OUTLOOK_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_outlook_get_message("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
