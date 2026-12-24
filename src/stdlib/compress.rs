//! `blasto:compress`: gzip through flate2 or a Worker's compression streams.
use super::{Function, Input, Module, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "compress",
    uses_http: false,
    functions: &[
        Function {
            name: "gzip",
            rust: "blasto_compress_gzip",
            inputs: &[Input::Text("text")],
        },
        Function {
            name: "gunzip",
            rust: "blasto_compress_gunzip",
            inputs: &[Input::Text("base64Data")],
        },
    ],
    options: &[],
    options_type: "",
    renamed: &[
        ("compress", "gzip"),
        ("decompress", "gunzip"),
        ("ungzip", "gunzip"),
    ],
    runtime: include_str!("compress.rs.template"),
    offline: include_str!("compress_offline.rs.template"),
    native: include_str!("compress_native.rs.template"),
    crates: include_str!("compress.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("compress_worker.rs.template"),
        javascript: include_str!("compress_worker.mjs.template"),
    }),
};

// Compile the same checks that go into every generated program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("compress.rs.template");
    include!("compress_worker.rs.template");

    // Stand in for the Worker so a message can be inspected here.
    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    #[test]
    fn a_worker_gets_checked_text() {
        let message = blasto_compress_gzip("Tea\n".into()).unwrap();
        let data: serde_json::Value = serde_json::from_str(&message).unwrap();
        assert_eq!(data["module"], "compress");
        assert_eq!(data["action"], "gzip");
        assert_eq!(data["data"], "Tea\n");
        assert_eq!(data["reasons"][3], BLASTO_COMPRESS_TEXT);
        let large = "x".repeat(BLASTO_COMPRESS_LIMIT);
        assert!(blasto_compress_gzip(large.clone()).is_ok());
        assert!(blasto_compress_gzip(large + "x").is_err());
    }

    #[test]
    fn only_base64_reaches_the_unpacker() {
        for data in ["", "SGk=", "SA==", "+/+/"] {
            assert!(blasto_compress_gunzip(data.into()).is_ok(), "{data}");
        }
        for data in ["SGk", "S===", "S=Gk", "SG k", "SGk_", "caf\u{e9}"] {
            let reason = blasto_compress_gunzip(data.into()).unwrap_err();
            assert_eq!(reason, BLASTO_COMPRESS_BASE64, "{data}");
        }
        let large = "A".repeat(BLASTO_COMPRESS_LIMIT * 3 / 2);
        assert!(blasto_compress_gunzip(large.clone()).is_ok());
        assert!(blasto_compress_gunzip(large + "AAAA").is_err());
    }
}
