//! `blasto:asana`: List tasks and mark one done.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "asana",
    uses_http: false,
    functions: &[
        Function {
            name: "listTasks",
            rust: "blasto_asana_list_tasks",
            inputs: &[Input::Text("query")],
        },
        Function {
            name: "getTask",
            rust: "blasto_asana_get_task",
            inputs: &[Input::Text("id")],
        },
        Function {
            name: "createTask",
            rust: "blasto_asana_create_task",
            inputs: &[Input::Text("json")],
        },
        Function {
            name: "updateTask",
            rust: "blasto_asana_update_task",
            inputs: &[Input::Text("id"), Input::Text("json")],
        },
        Function {
            name: "deleteTask",
            rust: "blasto_asana_delete_task",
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
            name: "urlEnv",
            rust: "url_env",
            kind: OptionKind::Env,
        },
    ],
    options_type: "BlastoAsanaOptions",
    renamed: &[],
    runtime: include_str!("asana.rs.template"),
    offline: include_str!("asana_offline.rs.template"),
    native: include_str!("asana_native.rs.template"),
    crates: include_str!("asana.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("asana_worker.rs.template"),
        javascript: include_str!("asana_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code, non_snake_case)]
mod runtime {
    use crate::json::quoted;

    include!("asana.rs.template");
    include!("asana_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_checked_call_keeps_secrets_out_of_the_request() {
        let result = blasto_asana_list_tasks("tea".into(), Default::default());
        assert!(result.is_ok(), "{result:?}");
        let data = message(result);
        assert_eq!(data["module"], "asana");
        assert_eq!(data["token"], "ASANA_ACCESS_TOKEN");
        assert!(data.get("secret").is_none());
    }

    #[test]
    fn bad_ids_and_text_are_rejected() {
        let result = blasto_asana_get_task("a/b".into(), Default::default());
        let reason = result.unwrap_err();
        assert!(
            reason.contains("ID") || reason.contains("name") || reason.contains("use "),
            "{reason}"
        );
    }
}
