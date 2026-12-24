//! `blasto:github`: REST calls to GitHub through the shared HTTP transport.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "github",
    uses_http: false,
    functions: &[
        Function {
            name: "getRepo",
            rust: "blasto_github_get_repo",
            inputs: &[Input::Text("owner"), Input::Text("repo")],
        },
        Function {
            name: "listIssues",
            rust: "blasto_github_list_issues",
            inputs: &[Input::Text("owner"), Input::Text("repo")],
        },
        Function {
            name: "createIssue",
            rust: "blasto_github_create_issue",
            inputs: &[
                Input::Text("owner"),
                Input::Text("repo"),
                Input::Text("issueJson"),
            ],
        },
        Function {
            name: "getUser",
            rust: "blasto_github_get_user",
            inputs: &[Input::Text("login")],
        },
        Function {
            name: "listPulls",
            rust: "blasto_github_list_pulls",
            inputs: &[Input::Text("owner"), Input::Text("repo")],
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
    options_type: "BlastoGithubOptions",
    renamed: &[("repo", "getRepo"), ("issues", "listIssues")],
    runtime: include_str!("github.rs.template"),
    offline: include_str!("github_offline.rs.template"),
    native: include_str!("github_native.rs.template"),
    crates: include_str!("github.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("github_worker.rs.template"),
        javascript: include_str!("github_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;
    include!("rest.rs.template");
    include!("github.rs.template");
    include!("github_worker.rs.template");
    include!("rest_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_worker_gets_names_of_variables_and_a_checked_path() {
        let none = BlastoGithubOptions::default;
        let data = message(blasto_github_get_repo("cafe".into(), "menu".into(), none()));
        assert_eq!(data["module"], "github");
        assert_eq!(data["action"], "getRepo");
        assert_eq!(data["method"], "GET");
        assert_eq!(data["tokenEnv"], "GITHUB_TOKEN");
        assert_eq!(data["baseEnv"], "GITHUB_API_BASE");
        assert_eq!(data["retries"], 2);
        let options = BlastoGithubOptions {
            token_env: Some("CAFE_TOKEN"),
            base_url_env: Some("CAFE_BASE"),
            max_retries: Some(0),
        };
        let data = message(blasto_github_get_repo(
            "cafe".into(),
            "menu".into(),
            options,
        ));
        assert_eq!(data["tokenEnv"], "CAFE_TOKEN");
        assert_eq!(data["baseEnv"], "CAFE_BASE");
        assert_eq!(data["retries"], 0);
    }

    #[test]
    fn bad_input_and_retries_give_a_reason() {
        let none = BlastoGithubOptions::default;
        let err = blasto_github_get_user("../x".into(), none()).unwrap_err();
        assert!(err.contains("name"), "{err}");
        let options = BlastoGithubOptions {
            max_retries: Some(11),
            ..none()
        };
        let err = blasto_github_get_repo("cafe".into(), "menu".into(), options).unwrap_err();
        assert!(err.contains("maxRetries"), "{err}");
    }
}
