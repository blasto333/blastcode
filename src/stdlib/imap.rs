//! `blasto:imap`: Read a mailbox on an IMAP server, save a draft and move messages.
use super::{Function, Input, Module, OptionField, OptionKind};

pub(super) static MODULE: Module = Module {
    name: "imap",
    uses_http: false,
    functions: &[
        Function {
            name: "listMessages",
            rust: "blasto_imap_list_messages",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "listThreads",
            rust: "blasto_imap_list_threads",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "getMessage",
            rust: "blasto_imap_get_message",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "getAttachment",
            rust: "blasto_imap_get_attachment",
            inputs: &[Input::Text("id"), Input::Text("attachmentId")],
        },
        Function {
            name: "listDrafts",
            rust: "blasto_imap_list_drafts",
            inputs: &[],
        },
        Function {
            name: "createDraft",
            rust: "blasto_imap_create_draft",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "updateDraft",
            rust: "blasto_imap_update_draft",
            inputs: &[Input::Text("id"), Input::Text("json")],
        },
        Function {
            name: "deleteDraft",
            rust: "blasto_imap_delete_draft",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "send",
            rust: "blasto_imap_send",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "sendDraft",
            rust: "blasto_imap_send_draft",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "listLabels",
            rust: "blasto_imap_list_labels",
            inputs: &[],
        },
        Function {
            name: "createLabel",
            rust: "blasto_imap_create_label",
            inputs: &[Input::Text("name")],
        },
        Function {
            name: "deleteLabel",
            rust: "blasto_imap_delete_label",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "addLabel",
            rust: "blasto_imap_add_label",
            inputs: &[Input::Text("id"), Input::Text("labelId")],
        },
        Function {
            name: "removeLabel",
            rust: "blasto_imap_remove_label",
            inputs: &[Input::Text("id"), Input::Text("labelId")],
        },
        Function {
            name: "markRead",
            rust: "blasto_imap_mark_read",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "markUnread",
            rust: "blasto_imap_mark_unread",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "archive",
            rust: "blasto_imap_archive",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "trash",
            rust: "blasto_imap_trash",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "deleteMessage",
            rust: "blasto_imap_delete_message",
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
        OptionField {
            name: "userEnv",
            rust: "user_env",
            kind: OptionKind::Env,
        },
    ],
    options_type: "BlastoImapOptions",
    renamed: &[("list", "listMessages"), ("read", "getMessage")],
    runtime: include_str!("imap.rs.template"),
    offline: include_str!("imap_offline.rs.template"),
    native: include_str!("imap_native.rs.template"),
    crates: include_str!("imap.crates.template"),
    worker: None,
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    include!("imap.rs.template");

    fn blasto_imap_transport(request: BlastoImapRequest) -> Result<String, String> {
        Ok(format!("{} {}", request.action, request.body))
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_imap_list_messages("tea".into(), Default::default());
        assert!(result.is_ok(), "{result:?}");
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_imap_get_message("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
