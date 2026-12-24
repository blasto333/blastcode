//! `blasto:supabase`: tables through the Supabase REST API.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "supabase",
    uses_http: false,
    functions: &[
        Function {
            name: "select",
            rust: "blasto_supabase_select",
            inputs: &[Input::Text("table"), Input::Text("query")],
        },
        Function {
            name: "insert",
            rust: "blasto_supabase_insert",
            inputs: &[Input::Text("table"), Input::Text("row")],
        },
        Function {
            name: "update",
            rust: "blasto_supabase_update",
            inputs: &[
                Input::Text("table"),
                Input::Text("query"),
                Input::Text("row"),
            ],
        },
        Function {
            name: "remove",
            rust: "blasto_supabase_remove",
            inputs: &[Input::Text("table"), Input::Text("query")],
        },
    ],
    options: &[
        OptionField {
            name: "endpointEnv",
            rust: "endpoint_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "tokenEnv",
            rust: "token_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "extraEnv",
            rust: "extra_env",
            kind: OptionKind::Env,
        },
    ],
    options_type: "BlastoSupabaseOptions",
    renamed: &[("from", "select"), ("delete", "remove")],
    runtime: include_str!("supabase.rs.template"),
    offline: include_str!("supabase_offline.rs.template"),
    native: include_str!("supabase_native.rs.template"),
    crates: include_str!("supabase.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("supabase_worker.rs.template"),
        javascript: include_str!("supabase_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("supabase.rs.template");
    include!("supabase_worker.rs.template");

    fn blasto_std_host(request: &str) -> Result<String, String> {
        if request.contains("missing") {
            return Err("HTTP 404".into());
        }
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn a_call_names_its_variables_and_path() {
        let none = BlastoSupabaseOptions::default();
        let data = message(blasto_supabase_select("table".into(), "query".into(), none));
        assert_eq!(data["module"], "supabase");
        assert_eq!(data["action"], "select");
        assert!(!data["path"].as_str().unwrap().is_empty());
        assert_eq!(data["endpoint"], "SUPABASE_URL");
        assert_eq!(data["token"], "SUPABASE_KEY");
    }

    #[test]
    fn empty_names_and_missing_items_give_a_reason() {
        let none = BlastoSupabaseOptions::default;
        assert!(blasto_supabase_plain("", "name").is_err());
        let missing = blasto_supabase_select("missing".into(), "missing".into(), none());
        assert!(missing.unwrap_err().contains("nothing was found"));
    }
}
