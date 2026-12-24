//! `blasto:slack`: REST calls to Slack through the shared HTTP transport.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "slack",
    uses_http: false,
    functions: &[
        Function {
            name: "postMessage",
            rust: "blasto_slack_post_message",
            inputs: &[Input::Text("channel"), Input::Text("text")],
        },
        Function {
            name: "updateMessage",
            rust: "blasto_slack_update_message",
            inputs: &[
                Input::Text("channel"),
                Input::Text("ts"),
                Input::Text("text"),
            ],
        },
        Function {
            name: "listChannels",
            rust: "blasto_slack_list_channels",
            inputs: &[],
        },
        Function {
            name: "getUser",
            rust: "blasto_slack_get_user",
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
            name: "baseUrlEnv",
            rust: "base_url_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "maxRetries",
            rust: "max_retries",
            kind: OptionKind::Count,
        },
    ],
    options_type: "BlastoSlackOptions",
    renamed: &[("send", "postMessage"), ("chatPostMessage", "postMessage")],
    runtime: include_str!("slack.rs.template"),
    offline: include_str!("slack_offline.rs.template"),
    native: include_str!("slack_native.rs.template"),
    crates: include_str!("slack.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("slack_worker.rs.template"),
        javascript: include_str!("slack_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;
    include!("rest.rs.template");
    include!("slack.rs.template");
    include!("slack_worker.rs.template");
    include!("rest_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_worker_gets_names_of_variables_and_a_checked_path() {
        let none = BlastoSlackOptions::default;
        let data = message(blasto_slack_post_message(
            "C123".into(),
            "Tea".into(),
            none(),
        ));
        assert_eq!(data["module"], "slack");
        assert_eq!(data["action"], "postMessage");
        assert_eq!(data["method"], "POST");
        assert_eq!(data["tokenEnv"], "SLACK_BOT_TOKEN");
        assert_eq!(data["baseEnv"], "SLACK_API_BASE");
        assert_eq!(data["retries"], 2);
        let options = BlastoSlackOptions {
            token_env: Some("CAFE_TOKEN"),
            base_url_env: Some("CAFE_BASE"),
            max_retries: Some(0),
        };
        let data = message(blasto_slack_post_message(
            "C123".into(),
            "Tea".into(),
            options,
        ));
        assert_eq!(data["tokenEnv"], "CAFE_TOKEN");
        assert_eq!(data["baseEnv"], "CAFE_BASE");
        assert_eq!(data["retries"], 0);
    }

    #[test]
    fn bad_input_and_retries_give_a_reason() {
        let none = BlastoSlackOptions::default;
        let err = blasto_slack_get_user("../x".into(), none()).unwrap_err();
        assert!(err.contains("id"), "{err}");
        let options = BlastoSlackOptions {
            max_retries: Some(11),
            ..none()
        };
        let err = blasto_slack_post_message("C123".into(), "Tea".into(), options).unwrap_err();
        assert!(err.contains("maxRetries"), "{err}");
    }
}
