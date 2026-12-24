//! `blasto:dropbox`: text files through the official Dropbox SDK, or through
//! Workers fetch on Cloudflare.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

const PATH: &[Input] = &[Input::Text("path")];

pub(super) static MODULE: Module = Module {
    name: "dropbox",
    uses_http: false,
    functions: &[
        Function {
            name: "download",
            rust: "blasto_dropbox_download",
            inputs: PATH,
        },
        Function {
            name: "upload",
            rust: "blasto_dropbox_upload",
            inputs: &[Input::Text("path"), Input::Text("body")],
        },
        Function {
            name: "deleteFile",
            rust: "blasto_dropbox_delete_file",
            inputs: PATH,
        },
        Function {
            name: "listFolder",
            rust: "blasto_dropbox_list_folder",
            inputs: PATH,
        },
    ],
    // The option names a variable. No option holds a token.
    options: &[OptionField {
        name: "tokenEnv",
        rust: "token_env",
        kind: OptionKind::Env,
    }],
    options_type: "BlastoDropboxOptions",
    renamed: &[
        ("getFile", "download"),
        ("putFile", "upload"),
        ("delete", "deleteFile"),
        ("listFiles", "listFolder"),
    ],
    runtime: include_str!("dropbox.rs.template"),
    offline: include_str!("dropbox_offline.rs.template"),
    native: include_str!("dropbox_native.rs.template"),
    crates: include_str!("dropbox.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("dropbox_worker.rs.template"),
        javascript: include_str!("dropbox_worker.mjs.template"),
    }),
};

// Compile the same request checks that go into every generated program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("dropbox.rs.template");
    include!("dropbox_worker.rs.template");

    // Stand in for the Worker so a message can be inspected here.
    fn blasto_std_host(request: &str) -> Result<String, String> {
        if request.contains("missing.txt") {
            return Err("HTTP 409 path/not_found/".into());
        }
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn each_call_sends_its_own_parts_and_only_the_name_of_the_token() {
        let none = BlastoDropboxOptions::default;
        let path = || "/menus/\"today\".txt".to_owned();
        for (result, action, body) in [
            (blasto_dropbox_download(path(), none()), "download", ""),
            (
                blasto_dropbox_upload(path(), "Tea".into(), none()),
                "upload",
                "Tea",
            ),
            (blasto_dropbox_delete_file(path(), none()), "deleteFile", ""),
            (blasto_dropbox_list_folder(path(), none()), "listFolder", ""),
        ] {
            let data = message(result);
            assert_eq!(data["module"], "dropbox");
            assert_eq!(data["action"], action);
            assert_eq!(data["path"], path());
            assert_eq!(data["body"], body);
            assert_eq!(data["token"], "DROPBOX_ACCESS_TOKEN");
        }
        let options = BlastoDropboxOptions {
            token_env: Some("CAFE_TOKEN"),
        };
        let data = message(blasto_dropbox_download(path(), options));
        assert_eq!(data["token"], "CAFE_TOKEN");
    }

    #[test]
    fn only_a_list_can_use_the_top_folder() {
        for (folder, sent) in [("", ""), ("/", ""), ("/menus/", "/menus"), ("/a/b", "/a/b")] {
            let list = blasto_dropbox_list_folder(folder.into(), Default::default());
            assert_eq!(message(list)["path"], sent);
        }
        for path in [
            "",
            "/",
            "menus/today.txt",
            "/menus/",
            "//today.txt",
            "/../today.txt",
            "/menus/./today.txt",
            "/a\nb",
            "/today ",
            &format!("/{}", "x".repeat(4096)),
        ] {
            let result = blasto_dropbox_delete_file(path.into(), Default::default());
            assert!(result.unwrap_err().contains("starts with /"), "{path:?}");
        }
        for folder in ["//", "menus", "/menus//"] {
            let list = blasto_dropbox_list_folder(folder.into(), Default::default());
            assert!(list.is_err(), "{folder}");
        }
    }

    #[test]
    fn a_rejection_has_a_fixed_reason_or_a_status() {
        let missing = blasto_dropbox_download("/missing.txt".into(), Default::default());
        assert_eq!(missing.unwrap_err(), "nothing in Dropbox has this path");
        for (reply, reason) in [
            ("HTTP 401 expired_access_token/", "or lack a permission"),
            ("HTTP 403 ", "may not do that"),
            ("HTTP 409 path/not_file/", "this path is a folder"),
            ("HTTP 409 path_lookup/not_found/", "has this path"),
            ("HTTP 409 path/conflict/folder/", "is in the way"),
            ("HTTP 409 path/insufficient_space/", "account is full"),
            ("HTTP 409 too_many_write_operations/", "Try again later"),
            ("HTTP 409 ", "Dropbox rejected the request"),
            ("HTTP 429 too_many_requests/", "Try again later"),
            ("HTTP 500 ", "with HTTP 500"),
            ("the Dropbox call failed", "the Dropbox call failed"),
        ] {
            let text = blasto_dropbox_reply(reply.into());
            assert!(text.ends_with(reason), "{text}");
        }
    }

    #[test]
    fn tokens_and_text_are_checked() {
        assert!(blasto_dropbox_token("sl.sample-Token_1"));
        for token in ["", "two words", "a\r\nX: b", "caf\u{e9}"] {
            assert!(!blasto_dropbox_token(token), "{token:?}");
        }
        let large = "x".repeat(BLASTO_DROPBOX_LIMIT);
        let put = |body: String| blasto_dropbox_upload("/a".into(), body, Default::default());
        assert!(put(large.clone()).is_ok());
        assert!(blasto_dropbox_text(large.clone().into_bytes()).is_ok());
        let large = large + "x";
        assert!(blasto_dropbox_text(large.clone().into_bytes()).is_err());
        assert!(put(large).is_err());
        assert!(blasto_dropbox_text(vec![0xff]).is_err());
        assert!(blasto_dropbox_text(b"a\0b".to_vec()).is_err());
    }
}
