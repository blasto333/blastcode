//! `blasto:sql`: checked statements through sqlx or a Cloudflare D1 binding.
use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};

const INPUTS: &[Input] = &[Input::Text("sql"), Input::Optional("params", "[]")];

pub(super) static MODULE: Module = Module {
    name: "sql",
    functions: &[
        Function {
            name: "query",
            rust: "blasto_sql_query",
            inputs: INPUTS,
        },
        Function {
            name: "queryOne",
            rust: "blasto_sql_query_one",
            inputs: INPUTS,
        },
        Function {
            name: "execute",
            rust: "blasto_sql_execute",
            inputs: INPUTS,
        },
    ],
    options: &[
        OptionField {
            name: "urlEnv",
            rust: "url_env",
            kind: OptionKind::Env,
        },
        OptionField {
            name: "binding",
            rust: "binding",
            kind: OptionKind::Name { dash: false },
        },
    ],
    options_type: "BlastoSqlOptions",
    renamed: &[
        ("exec", "execute"),
        ("run", "execute"),
        ("all", "query"),
        ("first", "queryOne"),
    ],
    runtime: include_str!("sql.rs.template"),
    offline: include_str!("sql_offline.rs.template"),
    native: include_str!("sql_native.rs.template"),
    crates: include_str!("sql.crates.template"),
    worker: Some(WorkerHost {
        rust: include_str!("sql_worker.rs.template"),
        javascript: include_str!("sql_worker.mjs.template"),
    }),
};

// Compile the same statement checks that go into every generated program.
#[cfg(test)]
#[allow(dead_code)]
mod runtime {
    use crate::json::quoted;

    include!("sql.rs.template");
    include!("sql_worker.rs.template");

    // Stand in for the Worker so a message can be inspected here.
    fn blasto_std_host(request: &str) -> Result<String, String> {
        Ok(request.to_owned())
    }

    fn message(result: Result<String, String>) -> serde_json::Value {
        serde_json::from_str(&result.unwrap()).unwrap()
    }

    #[test]
    fn values_travel_beside_the_statement() {
        let sql = "SELECT * FROM menu WHERE name = ?";
        let values = r#"["Tea'; DROP TABLE menu; --"]"#;
        let none = BlastoSqlOptions::default();
        let data = message(blasto_sql_query(sql.into(), values.into(), none));
        assert_eq!(data["module"], "sql");
        assert_eq!(data["action"], "query");
        assert_eq!(data["sql"], sql);
        assert_eq!(data["values"], values);
        assert_eq!(data["binding"], "DB");

        let options = BlastoSqlOptions {
            binding: Some("MENU_DB"),
            ..Default::default()
        };
        let data = message(blasto_sql_query_one(sql.into(), "[]".into(), options));
        assert_eq!(data["action"], "queryOne");
        assert_eq!(data["binding"], "MENU_DB");
        let none = BlastoSqlOptions::default();
        let data = message(blasto_sql_execute(sql.into(), " [1] ".into(), none));
        assert_eq!(data["action"], "execute");
    }

    #[test]
    fn the_address_comes_from_a_named_variable() {
        let prepare =
            |options| blasto_sql_prepare("query", "SELECT 1".into(), "[]".into(), options);
        let request = prepare(BlastoSqlOptions::default()).unwrap();
        assert_eq!(request.url_env, "DATABASE_URL");
        let request = prepare(BlastoSqlOptions {
            url_env: Some("MENU_URL"),
            binding: None,
        });
        assert_eq!(request.unwrap().url_env, "MENU_URL");

        for (url, connections) in [
            ("postgres://localhost/menu", Some(5)),
            ("postgresql://localhost/menu", Some(5)),
            ("mysql://localhost/menu", Some(5)),
            ("sqlite://menu.db?mode=rwc", Some(1)),
            ("sqlite::memory:", Some(1)),
            ("https://example.com", None),
            ("menu.db", None),
        ] {
            assert_eq!(blasto_sql_connections(url), connections, "{url}");
        }
    }

    #[test]
    fn mistakes_and_large_text_give_a_reason() {
        let check = |sql: &str, values: &str| {
            let none = BlastoSqlOptions::default();
            blasto_sql_prepare("query", sql.into(), values.into(), none).map(|_| ())
        };
        assert!(check("SELECT 1", "[]").is_ok());
        for (sql, values) in [
            (" ", "[]"),
            ("SELECT\0", "[]"),
            ("SELECT 1", ""),
            ("SELECT 1", "[1"),
            ("SELECT 1", r#"{"id":1}"#),
        ] {
            assert!(check(sql, values).is_err(), "{sql:?} {values:?}");
        }
        let large = "x".repeat(BLASTO_SQL_LIMIT);
        assert!(check(&large[2..], "[]").is_ok());
        assert!(check(&large, "[]").is_err());
        assert!(blasto_sql_text(large.clone()).is_ok());
        assert!(blasto_sql_text(large + "x").is_err());
    }

    #[test]
    fn a_rejection_shows_only_a_short_code() {
        for (code, reason) in [
            (Some("42P01"), "with code 42P01"),
            (Some("1"), "with code 1"),
            (Some("14"), "could not open the SQLite file"),
            (Some("28P01"), "user name or password"),
            (Some("28000"), "user name or password"),
        ] {
            assert!(blasto_sql_rejected(code).ends_with(reason), "{code:?}");
        }
        for code in [None, Some("sam:pw@example")] {
            let reason = blasto_sql_rejected(code);
            assert_eq!(reason, "the database rejected the statement");
        }
    }
}
