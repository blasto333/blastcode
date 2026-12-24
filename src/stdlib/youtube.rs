//! `blasto:youtube`: Search videos and read a channel's uploads.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "youtube",
    uses_http: false,
    functions: &[
        Function {
            name: "search",
            rust: "blasto_youtube_search",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "getVideo",
            rust: "blasto_youtube_get_video",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "listPlaylists",
            rust: "blasto_youtube_list_playlists",
            inputs: &[Input::Text("query")],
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
    options_type: "BlastoYoutubeOptions",
    renamed: &[],
    runtime: include_str!("youtube.rs.template"),
    offline: include_str!("youtube_offline.rs.template"),
    native: include_str!("youtube_native.rs.template"),
    crates: include_str!("youtube.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("youtube_worker.rs.template"),
        javascript: include_str!("youtube_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("youtube.rs.template");
    include!("youtube_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_youtube_search("tea".into(), Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "youtube");
        assert_eq!(data["token"], "YOUTUBE_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_youtube_get_video("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
