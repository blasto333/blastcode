//! `blasto:gdrive`: text files in Google Drive through its REST API. Google's
//! own library signs in when a native program has no access token.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

const FILE: &[Input] = &[Input::Text("fileId")];

pub(super) static MODULE: Module = Module {
    name: "gdrive",
    uses_http: false,
    functions: &[
        Function {
            name: "download",
            rust: "blasto_gdrive_download",
            inputs: FILE,
        },
        Function {
            name: "upload",
            rust: "blasto_gdrive_upload",
            inputs: &[Input::Text("name"), Input::Text("body")],
        },
        Function {
            name: "deleteFile",
            rust: "blasto_gdrive_delete_file",
            inputs: FILE,
        },
        Function {
            name: "listFiles",
            rust: "blasto_gdrive_list_files",
            inputs: &[Input::Text("query")],
        },
    ],
    // The option names a variable. No option holds a token.
    options: &[OptionField {
        name: "tokenEnv",
        rust: "token_env",
        kind: OptionKind::Env,
    }],
    options_type: "BlastoGdriveOptions",
    renamed: &[
        ("getFile", "download"),
        ("putFile", "upload"),
        ("delete", "deleteFile"),
        ("listFolder", "listFiles"),
    ],
    runtime: include_str!("gdrive.rs.template"),
    offline: include_str!("gdrive_offline.rs.template"),
    native: include_str!("gdrive_native.rs.template"),
    crates: include_str!("gdrive.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("gdrive_worker.rs.template"),
        javascript: include_str!("gdrive_worker.mjs.template"),
    }),
};

// Compile the same request checks that go into every generated program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("gdrive.rs.template");
    include!("gdrive_worker.rs.template");

    const FILES: &str = "https://www.googleapis.com/drive/v3/files";

    // Stand in for the Worker so a message can be inspected here.
    fn blasto_std_host(request: &str) -> Result<String, String> {
        if request.contains("missing") {
            return Err("HTTP 404 notFound".into());
        }
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_file_id_becomes_one_address() {
        let none = BlastoGdriveOptions::default;
        let file = || "1aB_c-9".to_owned();
        let address = format!("{FILES}/1aB_c-9?supportsAllDrives=true");
        let data = message(blasto_gdrive_download(file(), none()));
        assert_eq!(data["module"], "gdrive");
        assert_eq!(data["action"], "download");
        assert_eq!(data["method"], "GET");
        assert_eq!(data["url"], format!("{address}&alt=media"));
        assert_eq!(data["type"], "");
        assert_eq!(data["token"], "GOOGLE_DRIVE_ACCESS_TOKEN");

        let options = BlastoGdriveOptions {
            token_env: Some("CAFE_TOKEN"),
        };
        let data = message(blasto_gdrive_delete_file(file(), options));
        assert_eq!(data["method"], "DELETE");
        assert_eq!(data["url"], address);
        assert_eq!(data["token"], "CAFE_TOKEN");

        for id in ["", "root", "a/b", "..", "a?b", "a b", &"x".repeat(257)] {
            for result in [
                blasto_gdrive_download(id.into(), none()),
                blasto_gdrive_delete_file(id.into(), none()),
            ] {
                assert!(result.unwrap_err().contains("use a file ID"), "{id}");
            }
        }
    }

    #[test]
    fn a_search_is_encoded_and_skips_the_trash_when_empty() {
        let list = |query: &str| blasto_gdrive_list_files(query.into(), Default::default());
        for (query, sent) in [
            ("", "trashed%20%3D%20false"),
            (" ", "trashed%20%3D%20false"),
            (
                "name = 'a&b' and trashed = false",
                "name%20%3D%20%27a%26b%27%20and%20trashed%20%3D%20false",
            ),
        ] {
            let data = message(list(query));
            let url = data["url"].as_str().unwrap();
            assert!(url.starts_with(&format!("{FILES}?q={sent}&fields=")));
        }
        assert!(list(&"x".repeat(4096)).is_ok());
        assert!(list(&"x".repeat(4097)).is_err());
        assert!(list("a\0b").is_err());
    }

    #[test]
    fn a_new_file_travels_with_its_name() {
        let upload = |name: &str, body: &str| {
            blasto_gdrive_upload(name.into(), body.into(), Default::default())
        };
        let data = message(upload("\"today\".txt", "Tea"));
        assert_eq!(data["method"], "POST");
        assert_eq!(
            data["url"],
            "https://www.googleapis.com/upload/drive/v3/files?uploadType=multipart&supportsAllDrives=true&fields=id"
        );
        assert_eq!(data["type"], "multipart/related; boundary=blasto-file");
        let body = data["body"].as_str().unwrap();
        let details = r#"{"name":"\"today\".txt","mimeType":"text/plain"}"#;
        assert!(body.contains(&format!("\r\n\r\n{details}\r\n--blasto-file\r\n")));
        assert!(body.ends_with("\r\n\r\nTea\r\n--blasto-file--\r\n"));

        // Text that looks like the line between the parts gets another line.
        let text = "a\r\n--blasto-file--\r\nb";
        let (kind, body) = blasto_gdrive_multipart("{}", text);
        let line = kind.split_once("boundary=").unwrap().1;
        assert!(!text.contains(line));
        assert_eq!(body.matches(&format!("--{line}")).count(), 3);

        for name in ["", "a\nb", &"x".repeat(1025)] {
            assert!(upload(name, "Tea").unwrap_err().contains("file name"));
        }
        let large = "x".repeat(BLASTO_GDRIVE_LIMIT);
        assert!(upload("a", &large).is_ok());
        assert!(upload("a", &format!("{large}x")).is_err());
    }

    #[test]
    fn a_rejection_has_a_fixed_reason_or_a_status() {
        let missing = blasto_gdrive_download("missing".into(), Default::default());
        assert!(missing.unwrap_err().ends_with("has this ID"));
        for (action, reply, reason) in [
            ("download", "HTTP 401 authError", "may have expired"),
            ("download", "HTTP 403 fileNotDownloadable", "to download"),
            ("upload", "HTTP 403 storageQuotaExceeded", "is full"),
            ("upload", "HTTP 403 rateLimitExceeded", "Try again later"),
            ("upload", "HTTP 403 ", "may not do that"),
            ("upload", "HTTP 404 notFound", "with HTTP 404"),
            ("listFiles", "HTTP 400 invalid", "read this search"),
            ("listFiles", "HTTP 429 ", "Try again later"),
            ("listFiles", "HTTP 500 backendError", "with HTTP 500"),
            ("listFiles", "the call failed", "the call failed"),
        ] {
            let text = blasto_gdrive_reply(action, reply.into());
            assert!(text.ends_with(reason), "{text}");
        }
    }

    #[test]
    fn tokens_and_text_are_checked() {
        assert!(blasto_gdrive_valid("ya29.sample-Token_1"));
        for token in ["", "two words", "a\r\nX: b", "caf\u{e9}"] {
            assert!(!blasto_gdrive_valid(token), "{token:?}");
        }
        let large = "x".repeat(BLASTO_GDRIVE_LIMIT);
        assert!(blasto_gdrive_text(large.clone().into_bytes()).is_ok());
        assert!(blasto_gdrive_text((large + "x").into_bytes()).is_err());
        assert!(blasto_gdrive_text(vec![0xff]).is_err());
        assert!(blasto_gdrive_text(b"a\0b".to_vec()).is_err());
    }
}
