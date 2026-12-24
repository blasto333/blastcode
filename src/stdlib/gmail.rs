//! `blasto:gmail`: Read the café inbox, save a draft and send a reply from Gmail.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "gmail",
    uses_http: false,
    functions: &[
        Function {
            name: "listMessages",
            rust: "blasto_gmail_list_messages",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "listThreads",
            rust: "blasto_gmail_list_threads",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "getMessage",
            rust: "blasto_gmail_get_message",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "getAttachment",
            rust: "blasto_gmail_get_attachment",
            inputs: &[Input::Text("id"), Input::Text("attachmentId")],
        },
        Function {
            name: "listDrafts",
            rust: "blasto_gmail_list_drafts",
            inputs: &[],
        },
        Function {
            name: "createDraft",
            rust: "blasto_gmail_create_draft",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "updateDraft",
            rust: "blasto_gmail_update_draft",
            inputs: &[Input::Text("id"), Input::Text("json")],
        },
        Function {
            name: "deleteDraft",
            rust: "blasto_gmail_delete_draft",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "send",
            rust: "blasto_gmail_send",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "sendDraft",
            rust: "blasto_gmail_send_draft",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "listLabels",
            rust: "blasto_gmail_list_labels",
            inputs: &[],
        },
        Function {
            name: "createLabel",
            rust: "blasto_gmail_create_label",
            inputs: &[Input::Text("name")],
        },
        Function {
            name: "deleteLabel",
            rust: "blasto_gmail_delete_label",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "addLabel",
            rust: "blasto_gmail_add_label",
            inputs: &[Input::Text("id"), Input::Text("labelId")],
        },
        Function {
            name: "removeLabel",
            rust: "blasto_gmail_remove_label",
            inputs: &[Input::Text("id"), Input::Text("labelId")],
        },
        Function {
            name: "markRead",
            rust: "blasto_gmail_mark_read",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "markUnread",
            rust: "blasto_gmail_mark_unread",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "archive",
            rust: "blasto_gmail_archive",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "trash",
            rust: "blasto_gmail_trash",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "deleteMessage",
            rust: "blasto_gmail_delete_message",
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
    options_type: "BlastoGmailOptions",
    renamed: &[("list", "listMessages"), ("read", "getMessage")],
    runtime: include_str!("gmail.rs.template"),
    offline: include_str!("gmail_offline.rs.template"),
    native: include_str!("gmail_native.rs.template"),
    crates: include_str!("gmail.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("gmail_worker.rs.template"),
        javascript: include_str!("gmail_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("gmail.rs.template");
    include!("gmail_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_gmail_list_messages("tea".into(), Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "gmail");
        assert_eq!(data["token"], "GMAIL_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_gmail_get_message("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
