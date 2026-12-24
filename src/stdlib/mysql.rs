//! `blasto:mysql`: checked statements through sqlx, or a REST gateway on Workers.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

pub(super) static MODULE: Module = Module {
    name: "mysql",
    uses_http: false,
    functions: &[
        Function {
            name: "query",
            rust: "blasto_mysql_query",
            inputs: &[Input::Text("sql"), Input::Optional("params", "[]")],
        },
        Function {
            name: "queryOne",
            rust: "blasto_mysql_query_one",
            inputs: &[Input::Text("sql"), Input::Optional("params", "[]")],
        },
        Function {
            name: "execute",
            rust: "blasto_mysql_execute",
            inputs: &[Input::Text("sql"), Input::Optional("params", "[]")],
        },
    ],
    options: &[
        OptionField {
            name: "urlEnv",
            rust: "url_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "restEnv",
            rust: "rest_env",
            kind: OptionKind::Env,
        },
    ],
    options_type: "BlastoMysqlOptions",
    renamed: &[("all", "query"), ("first", "queryOne"), ("exec", "execute")],
    runtime: include_str!("mysql.rs.template"),
    offline: include_str!("mysql_offline.rs.template"),
    native: include_str!("mysql_native.rs.template"),
    crates: include_str!("mysql.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("mysql_worker.rs.template"),
        javascript: include_str!("mysql_worker.mjs.template"),
    }),
};

#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("mysql.rs.template");
    include!("mysql_worker.rs.template");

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
    fn values_travel_beside_the_statement() {
        let none = BlastoMysqlOptions::default();
        let data = message(blasto_mysql_query(
            "SELECT name FROM menu WHERE name = $1".into(),
            r#"["Tea"]"#.into(),
            none,
        ));
        assert_eq!(data["module"], "mysql");
        assert_eq!(data["action"], "query");
        assert_eq!(data["sql"], "SELECT name FROM menu WHERE name = $1");
    }

    #[test]
    fn mistakes_give_a_reason() {
        let none = BlastoMysqlOptions::default;
        assert!(blasto_mysql_query(" ".into(), "[]".into(), none()).is_err());
        assert!(blasto_mysql_query("SELECT 1".into(), "{}".into(), none()).is_err());
        let missing = blasto_mysql_query("SELECT missing".into(), "[]".into(), none());
        assert!(missing.unwrap_err().contains("nothing was found"));
    }
}
