//! `blasto:teams`: List teams and send a short message to a channel.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "teams",
    uses_http: false,
    functions: &[
        Function {
            name: "listTeams",
            rust: "blasto_teams_list_teams",
            inputs: &[],
        },
        Function {
            name: "listChannels",
            rust: "blasto_teams_list_channels",
            inputs: &[Input::Text("teamId")],
        },
        Function {
            name: "listMessages",
            rust: "blasto_teams_list_messages",
            inputs: &[Input::Text("teamId"), Input::Text("channelId")],
        },
        Function {
            name: "sendMessage",
            rust: "blasto_teams_send_message",
            inputs: &[
                Input::Text("teamId"),
                Input::Text("channelId"),
                Input::Text("json"),
            ],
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
    options_type: "BlastoTeamsOptions",
    renamed: &[],
    runtime: include_str!("teams.rs.template"),
    offline: include_str!("teams_offline.rs.template"),
    native: include_str!("teams_native.rs.template"),
    crates: include_str!("teams.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("teams_worker.rs.template"),
        javascript: include_str!("teams_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("teams.rs.template");
    include!("teams_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_teams_list_teams(Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "teams");
        assert_eq!(data["token"], "TEAMS_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_teams_list_channels("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
