//! `blasto:url`: web addresses through the url crate or a Worker's `URL`.
use super::{Function, Input, Module, WorkerHost};

const TEXT: &[Input] = &[Input::Text("text")];

pub(super) static MODULE: Module = Module {
    name: "url",
    uses_http: false,
    functions: &[
        Function {
            name: "parse",
            rust: "blasto_url_parse",
            inputs: &[Input::Text("urlText")],
        },
        Function {
            name: "encode",
            rust: "blasto_url_encode",
            inputs: TEXT,
        },
        Function {
            name: "decode",
            rust: "blasto_url_decode",
            inputs: TEXT,
        },
        Function {
            name: "join",
            rust: "blasto_url_join",
            inputs: &[Input::Text("base"), Input::Text("relative")],
        },
    ],
    options: &[],
    options_type: "",
    renamed: &[
        ("encodeURIComponent", "encode"),
        ("decodeURIComponent", "decode"),
        ("resolve", "join"),
        ("URL", "parse"),
    ],
    runtime: include_str!("url.rs.template"),
    offline: include_str!("url_offline.rs.template"),
    native: include_str!("url_native.rs.template"),
    crates: include_str!("url.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("url_worker.rs.template"),
        javascript: include_str!("url_worker.mjs.template"),
    }),
};

// Compile the same checks that go into every generated program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("url.rs.template");
    include!("url_worker.rs.template");

    // Stand in for the Worker so a message can be inspected here.
    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    #[test]
    fn encoded_text_comes_back_unchanged() {
        for (text, encoded) in [
            ("", ""),
            ("Tea-1_2.3~", "Tea-1_2.3~"),
            ("tea & cake/50%", "tea%20%26%20cake%2F50%25"),
            ("caf\u{e9}", "caf%C3%A9"),
        ] {
            assert_eq!(blasto_url_encode(text.into()), Ok(encoded.into()));
            assert_eq!(blasto_url_decode(encoded.into()), Ok(text.into()));
        }
        assert_eq!(blasto_url_decode("a+b%2f".into()), Ok("a+b/".into()));
        for text in ["%", "%2", "%zz", "%+1", "%\u{e9}"] {
            let reason = blasto_url_decode(text.into()).unwrap_err();
            assert!(reason.contains("two hex digits"), "{text}");
        }
        for text in ["%ff", "%00"] {
            assert!(blasto_url_decode(text.into()).is_err(), "{text}");
        }
    }

    #[test]
    fn a_worker_gets_both_parts_of_an_address() {
        let joined = blasto_url_join("https://example.com/a".into(), "b?c=\"d\"".into());
        let data: serde_json::Value = serde_json::from_str(&joined.unwrap()).unwrap();
        assert_eq!(data["module"], "url");
        assert_eq!(data["action"], "join");
        assert_eq!(data["url"], "https://example.com/a");
        assert_eq!(data["relative"], "b?c=\"d\"");
        let parsed = blasto_url_parse("x".repeat(8192)).unwrap();
        assert!(parsed.contains(r#""action":"parse""#));
        assert!(blasto_url_parse("x".repeat(8193)).is_err());
        assert!(blasto_url_encode("%".repeat(BLASTO_URL_LIMIT / 2)).is_err());
        assert!(blasto_url_decode("x".repeat(BLASTO_URL_LIMIT + 1)).is_err());
    }
}
