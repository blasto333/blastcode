//! `blasto:discord`: REST calls to Discord through the shared HTTP transport.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "discord",
    uses_http: false,
    functions: &[
        Function {
            name: "sendMessage",
            rust: "blasto_discord_send_message",
            inputs: &[Input::Text("channelId"), Input::Text("content")],
        },
        Function {
            name: "getChannel",
            rust: "blasto_discord_get_channel",
            inputs: &[Input::Text("channelId")],
        },
        Function {
            name: "editMessage",
            rust: "blasto_discord_edit_message",
            inputs: &[
                Input::Text("channelId"),
                Input::Text("messageId"),
                Input::Text("content"),
            ],
        },
        Function {
            name: "deleteMessage",
            rust: "blasto_discord_delete_message",
            inputs: &[Input::Text("channelId"), Input::Text("messageId")],
        },
        Function {
            name: "getMe",
            rust: "blasto_discord_get_me",
            inputs: &[],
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
    options_type: "BlastoDiscordOptions",
    renamed: &[("postMessage", "sendMessage")],
    runtime: include_str!("discord.rs.template"),
    offline: include_str!("discord_offline.rs.template"),
    native: include_str!("discord_native.rs.template"),
    crates: include_str!("discord.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("discord_worker.rs.template"),
        javascript: include_str!("discord_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;
    include!("rest.rs.template");
    include!("discord.rs.template");
    include!("discord_worker.rs.template");
    include!("rest_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_worker_gets_names_of_variables_and_a_checked_path() {
        let none = BlastoDiscordOptions::default;
        let data = message(blasto_discord_send_message(
            "123".into(),
            "Tea".into(),
            none(),
        ));
        assert_eq!(data["module"], "discord");
        assert_eq!(data["action"], "sendMessage");
        assert_eq!(data["method"], "POST");
        assert_eq!(data["tokenEnv"], "DISCORD_BOT_TOKEN");
        assert_eq!(data["baseEnv"], "DISCORD_API_BASE");
        assert_eq!(data["retries"], 2);
        let options = BlastoDiscordOptions {
            token_env: Some("CAFE_TOKEN"),
            base_url_env: Some("CAFE_BASE"),
            max_retries: Some(0),
        };
        let data = message(blasto_discord_send_message(
            "123".into(),
            "Tea".into(),
            options,
        ));
        assert_eq!(data["tokenEnv"], "CAFE_TOKEN");
        assert_eq!(data["baseEnv"], "CAFE_BASE");
        assert_eq!(data["retries"], 0);
    }

    #[test]
    fn bad_input_and_retries_give_a_reason() {
        let none = BlastoDiscordOptions::default;
        let err = blasto_discord_get_channel("../x".into(), none()).unwrap_err();
        assert!(err.contains("id"), "{err}");
        let options = BlastoDiscordOptions {
            max_retries: Some(11),
            ..none()
        };
        let err = blasto_discord_send_message("123".into(), "Tea".into(), options).unwrap_err();
        assert!(err.contains("maxRetries"), "{err}");
    }
}
