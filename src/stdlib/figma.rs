//! `blasto:figma`: Figma through the portable HTTP client.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "figma",
    uses_http: true,
    functions: &[
        Function {
            name: "getFile",
            rust: "blasto_figma_get_file",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "getFileNodes",
            rust: "blasto_figma_get_file_nodes",
            inputs: &[Input::Text("id"), Input::Text("ids")],
        },
        Function {
            name: "getComments",
            rust: "blasto_figma_get_comments",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "postComment",
            rust: "blasto_figma_post_comment",
            inputs: &[Input::Text("id"), Input::Text("json")],
        },
    ],
    options: &[
        OptionField {
            name: "tokenEnv",
            rust: "token_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "baseUrlEnv",
            rust: "base_url_env",
            kind: OptionKind::Env,
        },
    ],
    options_type: "BlastoFigmaOptions",
    renamed: &[],
    runtime: include_str!("figma.rs.template"),
    offline: include_str!("figma_offline.rs.template"),
    native: include_str!("figma_native.rs.template"),
    crates: "",
    worker: Some(WorkerHost {
        rust: include_str!("figma_worker.rs.template"),
        javascript: "",
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    include!("http.rs.template");
    include!("sdkrest.rs.template");
    include!("figma.rs.template");
    include!("figma_offline.rs.template");

    fn blasto_http_transport(_request: BlastoHttpRequest) -> Result<String, String> {
        Err("the network is off in tests".into())
    }

    #[test]
    fn every_call_stays_offline_and_rejects_bad_input() {
        let none = BlastoFigmaOptions::default;
        assert_eq!(
            blasto_figma_get_file("abc123".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_figma_get_file("bad id".into(), none())
            .unwrap_err()
            .contains("use an id"));
        assert_eq!(
            blasto_figma_get_file_nodes("abc123".into(), "tea".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_figma_get_file_nodes("bad id".into(), "tea".into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert_eq!(
            blasto_figma_get_comments("abc123".into(), none()).unwrap_err(),
            "the network is off in tests"
        );
        assert!(blasto_figma_get_comments("bad id".into(), none())
            .unwrap_err()
            .contains("use an id"));
        assert_eq!(
            blasto_figma_post_comment("abc123".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err(),
            "the network is off in tests"
        );
        assert!(
            blasto_figma_post_comment("bad id".into(), r#"{"ok":true}"#.into(), none())
                .unwrap_err()
                .contains("use an id")
        );
        assert!(
            blasto_figma_post_comment("abc123".into(), "not-json".into(), none())
                .unwrap_err()
                .contains("JSON")
        );
        let _ = none;
    }
}
